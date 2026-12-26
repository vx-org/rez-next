"""Trusted activation worker. Only the Rust parent speaks the JSON protocol.

This runs real Python. Isolation and the audit hook guard against accidental
side effects in a trusted repository, not against adversarial Python code.
"""

import ast
import contextlib
import importlib.util
import json
import os
import re
import sys
import types
from pathlib import Path


def send(**message):
    sys.__stdout__.buffer.write(json.dumps(message).encode("ascii") + b"\n")
    sys.__stdout__.buffer.flush()


def receive():
    return json.loads(sys.stdin.buffer.readline())


# Hooks may probe installations, but constructing an environment should not
# install files, edit the registry, launch tools or contact a remote service.
DENIED_EVENTS = {
    "os.chmod",
    "os.chown",
    "os.exec",
    "os.fork",
    "os.kill",
    "os.link",
    "os.mkdir",
    "os.remove",
    "os.rename",
    "os.rmdir",
    "os.spawn",
    "os.posix_spawn",
    "os.startfile",
    "os.symlink",
    "os.system",
    "os.truncate",
    "os.utime",
    "shutil.copyfile",
    "shutil.copytree",
    "shutil.move",
    "socket.bind",
    "socket.connect",
    "socket.getaddrinfo",
    "subprocess.Popen",
    "winreg.CreateKey",
    "winreg.DeleteKey",
    "winreg.DeleteValue",
    "winreg.LoadKey",
    "winreg.SaveKey",
    "winreg.SetValue",
}
WRITE_FLAGS = os.O_WRONLY | os.O_RDWR | os.O_APPEND | os.O_CREAT | os.O_TRUNC


def read_only(event, args):
    if event in DENIED_EVENTS or (event == "open" and args[2] & WRITE_FLAGS):
        raise PermissionError("Operation disabled during package activation: " + event)


class Version(str):
    def __getattr__(self, key):
        if key not in ("major", "minor", "patch"):
            raise AttributeError(key)
        index = ("major", "minor", "patch").index(key)
        parts = re.split(r"[.-]", self)
        if index >= len(parts):
            return None
        return int(parts[index]) if parts[index].isdigit() else parts[index]


def binding(package):
    return types.SimpleNamespace(**{**package, "version": Version(package["version"])})


class ResolvedContext:
    """Ask the host solver for a nested graph without activating its commands."""

    def __init__(self, package_requests):
        send(resolve=list(package_requests))
        reply = receive()
        if "error" in reply:
            raise RuntimeError(reply["error"])
        self.resolved_packages = [binding(package) for package in reply["packages"]]
        self.success = True

    def get_resolved_package(self, name):
        return next((p for p in self.resolved_packages if p.name == name), None)


class Stop(BaseException):
    pass


def load_include(base, name):
    if not isinstance(name, str) or not name.isidentifier():
        raise ValueError("Invalid module name")
    folder = Path(base) / ".rez" / "include"
    path = folder / (name + ".py")
    if not path.is_file():
        (path,) = folder.glob(name + "-*.py")
    path.resolve().relative_to(Path(base).resolve())
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise ImportError("Invalid included module")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def run_hook(data):
    packages = {p["name"]: binding(p) for p in data["packages"]}
    this = packages[data["name"]]
    values = data["environment"]
    actions = []
    variables = {
        # FunctionType in CPython 3.9 needs an explicit builtins namespace.
        "__builtins__": __builtins__,
        "__name__": "package",
        "this": this,
        "root": this.root,
        "base": this.base,
        "version": this.version,
        "name": this.name,
        "resolve": packages,
        "building": data["building"],
        "ephemerals": set(data["ephemerals"]),
    }

    def expand(value):
        value = str(value)
        for key in ("root", "base", "name", "version"):
            value = value.replace("{" + key + "}", str(variables[key]))
            value = value.replace("{this." + key + "}", str(variables[key]))
        for key in ("major", "minor", "patch"):
            value = value.replace(
                "{this.version." + key + "}", str(getattr(this.version, key))
            )
        return value

    def record(operation, **fields):
        actions.append({operation: fields})

    def change(operation, name, value=None):
        name = str(name)
        if os.name == "nt":
            name = name.upper()
        if not name or "=" in name or "\0" in name:
            raise ValueError("Invalid environment key")
        if operation in ("Unsetenv", "Resetenv"):
            record(operation, name=name)
            values.pop(name, None)
            if operation == "Resetenv" and name in os.environ:
                values[name] = os.environ[name]
            return
        value = expand(value)
        if "\0" in value:
            raise ValueError("Invalid environment value")
        record(operation, name=name, value=value)
        current = values.get(name, "")
        if operation == "SetenvIfEmpty" and current:
            return
        if current and operation == "PrependPath":
            value += os.pathsep + current
        elif current and operation == "AppendPath":
            value = current + os.pathsep + value
        values[name] = value

    def getenv(name, default=None):
        return values.get(
            name.upper() if os.name == "nt" else name, os.getenv(name, default)
        )

    class Variable:
        def __init__(self, name):
            self.name = name

        def __str__(self):
            return getenv(self.name, "")

        def value(self):
            return str(self)

        def set(self, value):
            change("Setenv", self.name, value)

        def unset(self):
            change("Unsetenv", self.name)

        def prepend(self, value):
            change("PrependPath", self.name, value)

        def append(self, value):
            change("AppendPath", self.name, value)

    class Environment:
        def __getattr__(self, name):
            return Variable(name)

        __getitem__ = __getattr__

        def __setattr__(self, name, value):
            change("Setenv", name, value)

        __setitem__ = __setattr__

    def stop(message="Package activation stopped"):
        raise Stop(expand(message))

    variables.update(
        env=Environment(),
        getenv=getenv,
        expandvars=expand,
        stop=stop,
        setenv=lambda key, value: change("Setenv", key, value),
        unsetenv=lambda key: change("Unsetenv", key),
        resetenv=lambda key: change("Resetenv", key),
        setenv_if_empty=lambda key, value: change("SetenvIfEmpty", key, value),
        prependenv=lambda key, value: change("PrependPath", key, value),
        appendenv=lambda key, value: change("AppendPath", key, value),
        alias=lambda key, value: record("Alias", name=str(key), value=expand(value)),
        info=lambda message: record("Info", message=expand(message)),
        error=lambda message: record("Error", message=expand(message)),
    )
    # Compile only the selected function. Top-level statements and decorators
    # from the descriptor are never executed in the worker.
    tree = ast.parse(data["source"], filename="package.py")
    (function,) = (
        n
        for n in tree.body
        if isinstance(n, ast.FunctionDef) and n.name == data["phase"]
    )
    args = function.args
    if args.posonlyargs or args.args or args.kwonlyargs or args.vararg or args.kwarg:
        raise ValueError("Unsupported package hook signature")
    for decorator in function.decorator_list:
        if not (
            isinstance(decorator, ast.Call)
            and isinstance(decorator.func, ast.Name)
            and decorator.func.id == "include"
            and not decorator.keywords
        ):
            raise ValueError("Unsupported package hook decorator")
        for arg in decorator.args:
            name = ast.literal_eval(arg)
            variables[name] = load_include(this.base, name)
    function.decorator_list = []
    module = compile(ast.Module(body=[function], type_ignores=[]), "package.py", "exec")
    # Bind the function's own code object directly so no module initializer
    # (including annotation expressions) can run during setup.
    (code,) = (
        item
        for item in module.co_consts
        if isinstance(item, types.CodeType) and item.co_name == function.name
    )
    variables[function.name] = types.FunctionType(code, variables)
    variables[function.name]()
    return actions


def main():
    # Expose the native solver to helpers without importing another Rez install.
    rez = types.ModuleType("rez")
    rez.resolved_context = types.ModuleType("rez.resolved_context")
    rez.resolved_context.ResolvedContext = ResolvedContext
    sys.modules.update({"rez": rez, "rez.resolved_context": rez.resolved_context})
    data = receive()
    sys.addaudithook(read_only)
    try:
        with contextlib.redirect_stdout(None), contextlib.redirect_stderr(None):
            actions = run_hook(data)
        send(actions=actions)
    except Stop as exc:
        send(error=str(exc)[:1024])
    except BaseException as exc:
        # Tracebacks and exception strings can include source code or secrets.
        send(error="Python activation failed (" + type(exc).__name__ + ")")
        # The parent discards stderr. Preserve a failing exit status even if
        # the error reply is lost while the child is shutting down.
        raise


if __name__ == "__main__":
    main()
