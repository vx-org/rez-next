#include <rez_next/runtime.hpp>
#include <rez_next/package_cache.hpp>
#include <rust/cxx.h>

#include <algorithm>
#include <chrono>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <set>
#include <stdexcept>
#include <string>
#include <string_view>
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
    const auto& app_pkg =
        resolved.packages[0].name == "sdk_app" ? resolved.packages[0] : resolved.packages[1];
    check(metadata(app_pkg, "studio_channel") == "\"stable\"", "typed string metadata");
    check(metadata(app_pkg, "studio_priority") == "42", "typed int metadata");
    check(metadata(app_pkg, "studio_enabled") == "true", "typed bool metadata");
    check(metadata(app_pkg, "studio_tags") == "[\"dcc\",\"agent\"]", "typed array metadata");
    check(metadata(app_pkg, "studio_limits") == "{\"max_workers\":4}", "typed object metadata");

    const auto plan = session->resolve_plan(view(requests));
    check(plan.schema_version == 1, "plan schema version");
    check(plan.packages.size() == resolved.packages.size(), "plan package count");
    std::vector<std::string> expected_keys;
    expected_keys.reserve(resolved.environment.size());
    for (const auto& entry : resolved.environment) {
        expected_keys.emplace_back(entry.name);
    }
    std::sort(expected_keys.begin(), expected_keys.end());
    check(plan.environment_keys.size() == expected_keys.size(), "plan key count");
    for (size_t i = 0; i < expected_keys.size(); ++i) {
        check(plan.environment_keys[i] == expected_keys[i], "plan key order");
    }

    const std::vector<rust::String> profile_b_requests{"sdk_app", "sdk_python>=3.11"};
    const auto profile_b = session->resolve(view(profile_b_requests));
    check(value(profile_b, "REZ_SDK_PYTHON_VERSION") == "3.11.0", "profile B version");
    const auto plan_b = session->resolve_plan(view(profile_b_requests));
    check(plan_b.schema_version == 1 && plan_b.packages.size() == profile_b.packages.size(),
          "profile B plan");

    bool conflict_failed = false;
    try {
        const std::vector<rust::String> conflict{"sdk_python>=3.11", "sdk_python<3.10"};
        session->resolve(view(conflict));
    } catch (const rust::Error&) {
        conflict_failed = true;
    }
    check(conflict_failed, "conflict error");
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

    const auto cache_root = std::filesystem::temp_directory_path() / "rez-next-cpp-cache";
    const auto source_root = std::filesystem::temp_directory_path() / "rez-next-cpp-source";
    std::filesystem::remove_all(cache_root);
    std::filesystem::remove_all(source_root);
    std::filesystem::create_directories(cache_root);
    std::filesystem::create_directories(source_root);
    {
        std::ofstream payload(source_root / "payload.txt");
        payload << "payload";
    }
    try {
        auto cache = rez_next::PackageCacheClient::open(cache_root.string());
        std::vector<std::string> cache_events;
        const auto hook_id = cache.add_hook([&cache_events](std::string_view event) {
            cache_events.emplace_back(event);
        });
        const std::string handle =
            R"({"name":"sdk_python","version":"3.11.0","index":null,"attributes":{}})";
        check(cache.get_cached_root(handle).find("\"statusName\":\"not_found\"") !=
                  std::string::npos,
              "cache miss");
        check(cache.add_variant(handle, source_root.string(), true).find(
                  "\"statusName\":\"created\"") != std::string::npos,
              "cache add");
        check(cache.remove_variant(handle).find("\"statusName\":\"removed\"") !=
                  std::string::npos,
              "cache remove");
        check(cache.clean().find("\"entriesDeleted\":1") != std::string::npos,
              "cache clean");
        std::set<std::string> operations;
        for (const auto& event : cache_events) {
            for (const auto& operation : {"lookup", "add", "remove", "clean"}) {
                if (event.find(std::string("\"operation\":\"") + operation + "\"") !=
                    std::string::npos) {
                    operations.insert(operation);
                }
            }
        }
        check(operations.size() == 4, "cache hook operations");
        const auto event_count = cache_events.size();
        const auto failing_hook_id = cache.add_hook([](std::string_view) {
            throw std::runtime_error("observer failure");
        });
        cache.get_cached_root(handle);
        check(cache.remove_hook(failing_hook_id), "remove failing hook");
        check(cache.remove_hook(hook_id), "remove cache hook");
        cache.get_cached_root(handle);
        check(cache_events.size() == event_count + 1, "removed cache hook");

        const auto benchmark_root = std::filesystem::temp_directory_path() /
                                    "rez-next-cpp-cache-benchmark";
        const auto benchmark_hook_root = std::filesystem::temp_directory_path() /
                                         "rez-next-cpp-cache-benchmark-hook";
        std::filesystem::remove_all(benchmark_root);
        std::filesystem::remove_all(benchmark_hook_root);
        std::filesystem::create_directories(benchmark_root);
        std::filesystem::create_directories(benchmark_hook_root);
        auto benchmark_cache = rez_next::PackageCacheClient::open(benchmark_root.string());
        auto benchmark_hook_cache =
            rez_next::PackageCacheClient::open(benchmark_hook_root.string());
        benchmark_cache.add_variant(handle, source_root.string(), true);
        benchmark_hook_cache.add_variant(handle, source_root.string(), true);
        benchmark_hook_cache.add_hook([](std::string_view) {});
        const auto measure = [&handle](rez_next::PackageCacheClient& target) {
            for (int i = 0; i < 50; ++i) target.get_cached_root(handle);
            std::vector<double> samples;
            for (int round = 0; round < 5; ++round) {
                const auto start = std::chrono::steady_clock::now();
                for (int i = 0; i < 1000; ++i) target.get_cached_root(handle);
                const auto elapsed = std::chrono::duration<double, std::micro>(
                    std::chrono::steady_clock::now() - start);
                samples.push_back(elapsed.count() / 1000.0);
            }
            std::sort(samples.begin(), samples.end());
            return samples[samples.size() / 2];
        };
        std::cout << "C++ package-cache lookup median " << measure(benchmark_cache)
                  << " us\n";
        std::cout << "C++ package-cache lookup with hook median "
                  << measure(benchmark_hook_cache) << " us\n";
        std::filesystem::remove_all(benchmark_root);
        std::filesystem::remove_all(benchmark_hook_root);
    } catch (...) {
        std::filesystem::remove_all(cache_root);
        std::filesystem::remove_all(source_root);
        throw;
    }
    std::filesystem::remove_all(cache_root);
    std::filesystem::remove_all(source_root);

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
