#pragma once

#include <rez_next/runtime.hpp>
#include <rust/cxx.h>

#include <functional>
#include <cstdint>
#include <algorithm>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace rez_next {

// C++ keeps the callback boundary in the host language. Rust returns the same
// JSON CacheEvent shape used by the Node and Python adapters.
using PackageCacheHook = std::function<void(std::string_view)>;
using PackageCacheHookId = std::uint64_t;

class PackageCacheClient {
 public:
  static PackageCacheClient open(const std::string& path, bool read_only = false) {
    return PackageCacheClient(open_package_cache(path, read_only));
  }

  explicit PackageCacheClient(rust::Box<PackageCache> cache)
      : cache_(std::move(cache)) {}

  PackageCacheClient(PackageCacheClient&&) noexcept = default;
  PackageCacheClient& operator=(PackageCacheClient&&) noexcept = default;
  PackageCacheClient(const PackageCacheClient&) = delete;
  PackageCacheClient& operator=(const PackageCacheClient&) = delete;

  PackageCacheHookId add_hook(PackageCacheHook hook) {
    const auto id = next_hook_id_++;
    hooks_.emplace_back(id, std::move(hook));
    return id;
  }

  bool remove_hook(PackageCacheHookId id) {
    const auto before = hooks_.size();
    hooks_.erase(std::remove_if(hooks_.begin(), hooks_.end(),
                                [id](const auto& entry) { return entry.first == id; }),
                 hooks_.end());
    return hooks_.size() != before;
  }

  void clear_hooks() { hooks_.clear(); }

  std::string get_cached_root(std::string_view handle_json) {
    auto result = cache_->get_cached_root(rust::Str(handle_json.data(), handle_json.size()));
    dispatch();
    return std::string(result);
  }

  std::string add_variant(std::string_view handle_json, std::string_view source_root,
                          bool force = false) {
    auto result = cache_->add_variant(
        rust::Str(handle_json.data(), handle_json.size()),
        rust::Str(source_root.data(), source_root.size()), force);
    dispatch();
    return std::string(result);
  }

  std::string remove_variant(std::string_view handle_json) {
    auto result = cache_->remove_variant(rust::Str(handle_json.data(), handle_json.size()));
    dispatch();
    return std::string(result);
  }

  std::string clean(std::uint64_t time_limit_secs = 0) {
    auto result = cache_->clean(time_limit_secs);
    dispatch();
    return std::string(result);
  }

  // Drain events when cache calls happen outside this wrapper's methods.
  void flush_events() { dispatch(); }

 private:
  void dispatch() {
    const auto events = cache_->poll_events();
    for (const auto& event : events) {
      const std::string value(event);
      const auto hooks = hooks_;
      for (const auto& entry : hooks) {
        try {
          entry.second(value);
        } catch (...) {
          // A telemetry hook cannot change the cache operation result.
        }
      }
    }
  }

  rust::Box<PackageCache> cache_;
  std::vector<std::pair<PackageCacheHookId, PackageCacheHook>> hooks_;
  PackageCacheHookId next_hook_id_ = 1;
};

}  // namespace rez_next
