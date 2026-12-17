fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("Misty Atmospheric Node 0.0.1-Dev");

    loop {
        log::info!("System operational");
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
}
