#pragma once

class MStatus {
public:
    constexpr explicit MStatus(bool success = true) : success_(success) {}
    constexpr explicit operator bool() const { return success_; }

private:
    bool success_;
};

namespace MS {
inline constexpr MStatus kSuccess{true};
}  // namespace MS
