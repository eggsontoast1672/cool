cmake_minimum_required(VERSION 3.31)

project(Cool CXX)

set(CMAKE_CXX_STANDARD 11)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_subdirectory(src/cool)
add_subdirectory(src/command)
