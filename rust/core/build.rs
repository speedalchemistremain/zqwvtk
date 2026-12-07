// free signals: https://194-242-56-10.sslip.io/m/gh
// macOS links a Python extension with `-undefined dynamic_lookup`: the symbols come from the
// interpreter that loads it. Nothing to do elsewhere, or without the `python` feature.
fn main() {
    #[cfg(feature = "python")]
    pyo3_build_config::add_extension_module_link_args();
}
