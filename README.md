# Building on Windows

Install msys2 MSYS2:

```
pacman -S --needed base-devel mingw-w64-ucrt-x86_64-toolchain
```

Add this to the path:
```
C:\msys64\ucrt64\bin
```

Open UCRT64
```
pacman --needed -S $MINGW_PACKAGE_PREFIX-{toolchain,make,cmake,rust,clang}
```