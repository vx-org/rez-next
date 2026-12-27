cmake_minimum_required(VERSION 3.16)

project(rez_next_maya_aura_view VERSION 0.1.0 LANGUAGES CXX)

option(AURA_VIEW_USE_FAKE_MAYA "Use the repository fake Maya SDK for smoke tests" OFF)
set(MAYA_LOCATION "" CACHE PATH "Maya installation root")

if(AURA_VIEW_USE_FAKE_MAYA)
    set(MAYA_INCLUDE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/tests/fake_maya_sdk/include")
    set(MAYA_LIBRARY "")
else()
    if(NOT MAYA_LOCATION)
        if(DEFINED ENV{MAYA_LOCATION})
            set(MAYA_LOCATION "$ENV{MAYA_LOCATION}")
        else()
            message(FATAL_ERROR "Set MAYA_LOCATION or enable AURA_VIEW_USE_FAKE_MAYA")
        endif()
    endif()
    find_path(MAYA_INCLUDE_DIR
        NAMES maya/MFnPlugin.h
        PATHS "${MAYA_LOCATION}/include"
        NO_DEFAULT_PATH
        REQUIRED
    )
    find_library(MAYA_LIBRARY
        NAMES OpenMaya OpenMaya.lib
        PATHS "${MAYA_LOCATION}/lib" "${MAYA_LOCATION}/lib/${CMAKE_SYSTEM_PROCESSOR}"
        NO_DEFAULT_PATH
        REQUIRED
    )
endif()

add_library(aura_view_plugin SHARED src/AuraViewPlugin.cpp)
target_compile_features(aura_view_plugin PRIVATE cxx_std_17)
target_include_directories(aura_view_plugin PRIVATE "${MAYA_INCLUDE_DIR}")
if(MAYA_LIBRARY)
    target_link_libraries(aura_view_plugin PRIVATE "${MAYA_LIBRARY}")
endif()

set_target_properties(aura_view_plugin PROPERTIES
    OUTPUT_NAME "AuraView"
    PREFIX ""
)
if(WIN32)
    set_target_properties(aura_view_plugin PROPERTIES SUFFIX ".mll")
elseif(APPLE)
    set_target_properties(aura_view_plugin PROPERTIES SUFFIX ".bundle")
else()
    set_target_properties(aura_view_plugin PROPERTIES SUFFIX ".so")
endif()

install(TARGETS aura_view_plugin
    LIBRARY DESTINATION plug-ins
    RUNTIME DESTINATION plug-ins
)
