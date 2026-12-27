#pragma once

#include "MObject.h"
#include "MStatus.h"

class MFnPlugin {
public:
    MFnPlugin(MObject, const char* = nullptr, const char* = nullptr, const char* = nullptr) {}

    template <typename Creator>
    MStatus registerCommand(const char*, Creator) {
        return MS::kSuccess;
    }

    MStatus deregisterCommand(const char*) { return MS::kSuccess; }
};
