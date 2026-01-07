fn main() {
    // This line forces the "hall pass" into the WASM build process.
    // By setting it here, we ensure the sub-builder sees it on Windows.
    std::env::set_var("WASM_BUILD_RUSTFLAGS", "-A internal_features");

    #[cfg(feature = "std")]
    {
        substrate_wasm_builder::WasmBuilder::build_using_defaults();
    }
}