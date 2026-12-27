name = "rez_next_maya_aura_view"
version = "0.1.0"

requires = ["cmake-3"]
optional_requires = ["maya-2024"]

def commands():
    env.AURA_VIEW_ROOT = "{root}"
    env.CMAKE_PREFIX_PATH.prepend("{root}")
