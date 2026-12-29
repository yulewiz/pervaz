#!/bin/bash
"/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" -b --factory-startup -P "$(cygpath -m "$(dirname "$(realpath "$0")")")/manzara.py" -- "$@" 2>&1 | grep -E "PARCA|Error|error:|line [0-9]+|Traceback" | grep -v HIP
