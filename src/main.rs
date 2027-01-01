fn main() {
    console_error_panic_hook::set_once();
    #[cfg(all(feature = "transport-probe", target_arch = "wasm32"))]
    caw_and_check::engine::transport_probe::link_probe();
    caw_and_check::mount();
}
