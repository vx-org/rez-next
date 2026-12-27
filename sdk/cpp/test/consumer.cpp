#include <rez_next/runtime.hpp>
#include <rust/cxx.h>

#include <filesystem>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
template <typename T>
rust::Slice<const T> view(const std::vector<T>& values) {
    return rust::Slice<const T>(values);
}

void check(bool condition, const char* message) {
    if (!condition) throw std::runtime_error(message);
}

std::string value(const rez_next::Resolution& resolved, const char* key) {
    for (const auto& entry : resolved.environment) {
        if (entry.name == key) return std::string(entry.value);
    }
    throw std::runtime_error(std::string("Missing environment variable ") + key);
}

std::string metadata(const rez_next::ResolvedPackage& package, const char* key) {
    for (const auto& entry : package.metadata) {
        if (entry.name == key) return std::string(entry.value);
    }
    throw std::runtime_error(std::string("Missing package metadata ") + key);
}
}  // namespace

int main() try {
    const std::vector<rust::String> repositories{"packages", "packages-secondary"};
    const std::vector<rez_next::Variable> parent{{"SDK_INPUT", "kept"}};
    auto session = rez_next::open_session(view(repositories), view(parent), {});
    const auto packages = session->packages("sdk_py", 10);
    check(session->skipped_families().empty(), "unexpected discovery error");
    check(packages.size() == 1 && packages[0].name == "sdk_python", "family");
    check(packages[0].has_description && packages[0].description == "Studio interpreter", "description");
    const auto versions = session->versions("sdk_python", "3.", 10);
    check(versions.size() == 2 && versions[0] == "3.11.0" && versions[1] == "3.9.0", "order");
    const auto candidates = session->complete("~sdk_python-3", 1);
    check(candidates.size() == 1 && candidates[0] == "~sdk_python-3.11.0", "completion");
    const std::vector<rust::String> requests{"sdk_app", "sdk_python<3.10"};
    const auto resolved = session->resolve(view(requests));
    check(resolved.packages.size() == 2, "transitive dependency");
    const auto app_metadata = resolved.packages[0].name == "sdk_app"
                                  ? resolved.packages[0].metadata
                                  : resolved.packages[1].metadata;
    bool has_optional_metadata = false;
    for (const auto& entry : app_metadata) {
        if (entry.name == "optional_requires" &&
            std::string(entry.value) == "[\"sdk_optional_tool-1\"]") {
            has_optional_metadata = true;
        }
    }
    check(has_optional_metadata, "optional metadata");
    check(value(resolved, "REZ_SDK_PYTHON_VERSION") == "3.9.0", "version selection");
    check(value(resolved, "SDK_INPUT") == "kept", "parent");
    check(std::filesystem::equivalent(std::filesystem::u8path(value(resolved, "SDK_ROOT")),
                                      "packages/sdk_app/1.0"), "materialized root");
    const std::vector<rust::String> virtual_request{"sdk_virtual"};
    const auto virtual_resolution = session->resolve(view(virtual_request));
    check(virtual_resolution.packages.size() == 1 &&
              virtual_resolution.packages[0].name == "sdk_provider",
          "virtual package");
    check(metadata(virtual_resolution.packages[0], "provides") ==
              "[\"sdk_virtual\"]",
          "virtual metadata");
    check(value(virtual_resolution, "REZ_SDK_PROVIDER_VERSION") == "1.0",
          "virtual package environment");
    const std::vector<rust::String> secondary_request{"sdk_secondary"};
    const auto secondary = session->resolve(view(secondary_request));
    check(secondary.packages.size() == 1 &&
              secondary.packages[0].name == "sdk_secondary",
          "secondary repository");
    bool failed = false;
    try {
        const std::vector<rust::String> missing{"sdk_missing"};
        session->resolve(view(missing));
    } catch (const rust::Error& error) {
        failed = std::string(error.what()).find("sdk_missing") != std::string::npos;
    }
    check(failed, "missing package error");
    session->refresh();
    check(session->complete("sdk_", 10).size() == 4, "refresh");
    std::cout << "C++ SDK consumer passed\n";
    return 0;
} catch (const std::exception& error) {
    std::cerr << error.what() << '\n';
    return 1;
}
