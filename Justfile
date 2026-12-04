[script]
[doc("icechunk requires these environment variable settings")]
wasm-test:
    export AR_wasm32_unknown_unknown="llvm-ar"
    export CC_wasm32_unknown_unknown="clang"
    export RUSTFLAGS=""
    export CFLAGS="" 
    export CXXFLAGS=""
    cd wasm
    wasm-pack test --firefox

[script]
wasm-build:
    export AR_wasm32_unknown_unknown="llvm-ar"
    export CC_wasm32_unknown_unknown="clang"
    export RUSTFLAGS=""
    export CFLAGS="" 
    export CXXFLAGS=""
    cd wasm
    cargo build --target wasm32-unknown-unknown