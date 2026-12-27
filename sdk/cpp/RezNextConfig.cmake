if(TARGET RezNext::Runtime)
    return()
endif()

get_filename_component(_rez_prefix "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)
add_library(RezNext::Runtime STATIC IMPORTED)
set_target_properties(RezNext::Runtime PROPERTIES
    IMPORTED_LOCATION "${_rez_prefix}/lib/${CMAKE_STATIC_LIBRARY_PREFIX}rez_next_cpp${CMAKE_STATIC_LIBRARY_SUFFIX}"
    INTERFACE_INCLUDE_DIRECTORIES "${_rez_prefix}/include"
    INTERFACE_COMPILE_FEATURES cxx_std_17
)
if(WIN32)
    target_link_libraries(RezNext::Runtime INTERFACE
        advapi32 bcrypt crypt32 iphlpapi kernel32 ntdll ole32 oleaut32
        secur32 shell32 user32 userenv ws2_32)
elseif(APPLE)
    target_link_libraries(RezNext::Runtime INTERFACE
        "-framework CoreFoundation" "-framework Security" "-framework SystemConfiguration")
else()
    find_package(Threads REQUIRED)
    target_link_libraries(RezNext::Runtime INTERFACE Threads::Threads ${CMAKE_DL_LIBS} m)
endif()
unset(_rez_prefix)
