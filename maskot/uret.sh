#!/bin/bash
"/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" -b --factory-startup -P "$(cygpath -m "$(dirname "$(realpath "$0")")")/uret.py" -- "$@" 2>&1 | grep -E "KLIP|KURULDU|Error|error:|line [0-9]+|Traceback" | grep -v HIP
