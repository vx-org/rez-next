#pragma once

#include "MArgList.h"
#include "MStatus.h"

class MPxCommand {
public:
    virtual ~MPxCommand() = default;
    virtual MStatus doIt(const MArgList&) { return MS::kSuccess; }
};
