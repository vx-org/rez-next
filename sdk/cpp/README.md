# rez-next for C++17

Extract the host ZIP. Point CMake's `CMAKE_PREFIX_PATH` at the extracted
directory. Use the matching CPU and compiler ABI (MSVC on Windows).

```cmake
find_package(RezNext CONFIG REQUIRED)
target_link_libraries(my_host PRIVATE RezNext::Runtime)
```

```cpp
#include <rez_next/runtime.hpp>
#include <rust/cxx.h>
#include <iostream>
#include <vector>

int main() try {
    const std::vector<rust::String> repositories{"packages"};
    const std::vector<rez_next::Variable> parent{};
    auto session = rez_next::open_session(
        rust::Slice<const rust::String>(repositories),
        rust::Slice<const rez_next::Variable>(parent), {});
    for (const auto& suggestion : session->complete("python-3.", 20)) {
        std::cout << suggestion << '\n';
    }
    const std::vector<rust::String> requests{"python-3"};
    const auto resolved = session->resolve(rust::Slice<const rust::String>(requests));
    for (const auto& package : resolved.packages) {
        std::cout << package.name << " " << package.root << '\n';
    }
    return 0;
} catch (const rust::Error& error) {
    std::cerr << error.what() << '\n';
    return 1;
}
```

All strings are UTF-8. Pass `{}` for default session options, or provide a
`rez_next::SessionOptions` with `platform`, `arch` and `follow_links`. Enable
links only for trusted development repositories and their link targets. The parent vector provides the
complete base environment. The library never changes the host environment.
Treat resolved variables as potentially sensitive.

Use `packages(prefix, limit)`, `versions(family, prefix, limit)` and
`complete(request, limit)` for editor queries. `resolve(requests)` returns
selected packages, exported tools, JSON-encoded extensible metadata and an
environment vector. Missing optional
version and root fields are empty strings. `has_description` distinguishes a
missing package description. An unsatisfied required request throws
`rust::Error`. Results own their strings. The session and vectors release their
resources automatically.

Prefix queries keep valid matches if a different family is unreadable.
Use `skipped_families()` to inspect omissions and `versions()` for an exact
diagnostic. Refresh clears the list.

Calls block, so schedule them on a worker thread in an editor. Keep one
session per repository set and call `refresh()` between queries after edits.
Serialize refresh and destruction with outstanding calls. Only activate trusted
package definitions.

## Payload package-cache hooks

Include `rez_next/package_cache.hpp` for a C++ callback wrapper over the same
Rust `CacheEvent` JSON contract used by the Node and Python adapters.

```cpp
#include <rez_next/package_cache.hpp>

auto cache = rez_next::PackageCacheClient::open("/var/tmp/rez-cache");
cache.add_hook([](std::string_view event_json) {
    // Decode operation, status and paths in the host application.
    std::cerr << event_json << '\n';
});
const std::string handle =
    R"({"name":"python","version":"3.12.0","index":null,"attributes":{}})";
cache.get_cached_root(handle);
```

The wrapper dispatches `lookup`, `add`, `remove` and `clean` events after each
operation. `add_hook` returns a numeric id that can be passed to
`remove_hook`, while `clear_hooks` removes all callbacks. Hook exceptions are
isolated from cache results. `flush_events()` drains events when an application
calls the generated bridge directly.
