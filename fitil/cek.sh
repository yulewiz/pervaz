#!/bin/bash
# cek.sh cikti.npz pk ornek poz.json
"/c/Program Files/Blender Foundation/Blender 5.3/blender.exe" -b --factory-startup -P "$(cygpath -m "$(dirname "$(realpath "$0")")")/dene.py" -- "$@" 2>&1 | grep -E "KARE|Error|error|line [0-9]+|Traceback"
