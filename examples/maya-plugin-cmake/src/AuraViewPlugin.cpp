#include <maya/MArgList.h>
#include <maya/MFnPlugin.h>
#include <maya/MGlobal.h>
#include <maya/MObject.h>
#include <maya/MPxCommand.h>

namespace {
class AuraViewCommand final : public MPxCommand {
public:
    static void* creator() { return new AuraViewCommand(); }

    MStatus doIt(const MArgList&) override {
        MGlobal::displayInfo("rez-next Aura View plugin loaded");
        return MS::kSuccess;
    }
};
}  // namespace

MStatus initializePlugin(MObject object) {
    MFnPlugin plugin(object, "vx-org", "0.1.0", "Any");
    return plugin.registerCommand("rezNextAuraView", AuraViewCommand::creator);
}

MStatus uninitializePlugin(MObject object) {
    MFnPlugin plugin(object);
    return plugin.deregisterCommand("rezNextAuraView");
}
