#!/usr/bin/env bash
# 设置 MSVC 工具链环境变量，覆盖 Git Bash 的 link.exe 等。
# 用法：source ./scripts/msvc-env.sh && cargo check

set -e

MSVC_VER="14.44.35207"
SDK_VER="10.0.26100.0"

# 使用 cygpath -w 把 POSIX 路径转换为 Windows 路径（MSVC link.exe 是 Windows 原生程序）。
MSVC_BIN_WIN=$(cygpath -w "/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/${MSVC_VER}/bin/Hostx64/x64")
MSVC_INCLUDE_WIN=$(cygpath -w "/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/${MSVC_VER}/include")
MSVC_LIB_WIN=$(cygpath -w "/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/${MSVC_VER}/lib/x64")
SDK_INCLUDE_WIN=$(cygpath -w "/c/Program Files (x86)/Windows Kits/10/Include/${SDK_VER}")
SDK_LIB_WIN=$(cygpath -w "/c/Program Files (x86)/Windows Kits/10/Lib/${SDK_VER}")

# 把 MSVC bin 放到 PATH 最前（POSIX 格式即可）
MSVC_BIN="/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/VC/Tools/MSVC/${MSVC_VER}/bin/Hostx64/x64"
export PATH="$MSVC_BIN:$PATH"

# MSVC link.exe / cl.exe 使用 ; 分隔的 Windows 路径
export INCLUDE="${MSVC_INCLUDE_WIN};${SDK_INCLUDE_WIN}/ucrt;${SDK_INCLUDE_WIN}/um;${SDK_INCLUDE_WIN}/shared;${SDK_INCLUDE_WIN}/winrt;${SDK_INCLUDE_WIN}/cppwinrt"

export LIB="${MSVC_LIB_WIN};${SDK_LIB_WIN}/ucrt/x64;${SDK_LIB_WIN}/um/x64"

# 验证 link.exe 现在是 MSVC 的
echo "link.exe resolved to: $(which link.exe)"
echo "LIB[0]: ${LIB%%;*}"
echo "INCLUDE[0]: ${INCLUDE%%;*}"