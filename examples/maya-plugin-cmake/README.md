# Maya plug-in CMake example

This example is a small C++17 Maya plug-in target driven by a Rez-style
`package.py`. It is intentionally independent from the private Aura View source
tree. Replace `src/AuraViewPlugin.cpp` with the real Aura View command or module
sources and keep the same CMake/package boundary.

## Build with a packaged Maya SDK

Resolve the tools and Maya package into the child process, then configure and
build the plug-in in one command.

```powershell
rez-next env --paths $env:REZ_PACKAGES_PATH cmake-3 maya-2024 -- `
  python examples/maya-plugin-cmake/build.py --maya-location $env:MAYA_LOCATION
```

The package definition declares `cmake-3` as required and `maya-2024` as an
optional compatibility package. A studio can provide a different Maya family
or set `MAYA_LOCATION` explicitly. The resulting plug-in uses `.mll` on Windows,
`.bundle` on macOS and `.so` on Linux.

## Run the CMake smoke build without Maya

The repository includes a tiny header-only fake Maya SDK for build validation.
It exercises CMake configuration, C++ compilation and the platform plug-in
suffix without requiring Autodesk Maya.

```powershell
vx uv run --no-project python examples/maya-plugin-cmake/build.py --fake-maya `
  --build-dir examples/maya-plugin-cmake/build-smoke
```

For shared studio development, keep the source and package repositories in the
same `rez-next env` invocation. The resolved environment is applied only to the
build child process and does not modify the parent shell.
