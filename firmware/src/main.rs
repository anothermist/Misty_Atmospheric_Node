use bme280::i2c::BME280;
use esp_idf_svc::hal::{
    delay::FreeRtos,
    i2c::{I2cConfig, I2cDriver},
    peripherals::Peripherals,
    units::*,
};
use esp_idf_svc::sys::EspError;
use std::{thread::sleep, time::Duration};

fn main() -> Result<(), EspError> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    println!("Misty Atmospheric Node 0.0.002");

    let p = Peripherals::take()?;

    sleep(Duration::from_millis(500));

    let i2c = I2cDriver::new(
        p.i2c0,
        p.pins.gpio21,
        p.pins.gpio22,
        &I2cConfig::new().baudrate(100.kHz().into()),
    )?;

    let mut sensor = BME280::new_primary(i2c);
    let mut delay = FreeRtos;

    loop {
        match sensor.init(&mut delay) {
            Ok(()) => break,
            Err(e) => {
                println!("BME280 initialization error: {:?}", e);
                sleep(Duration::from_secs(3));
            }
        }
    }

    println!("BME280 initialized");

    loop {
        match sensor.measure(&mut delay) {
            Ok(m) => {
                println!(
                    "Temperature: {:.2} C | Humidity: {:.2} % | Pressure: {:.2} hPa | {:.2} mmHg",
                    m.temperature,
                    m.humidity,
                    m.pressure / 100.0,
                    m.pressure / 133.322
                );
            }
            Err(e) => println!("Measurement error: {:?}", e),
        }

        sleep(Duration::from_secs(3));
    }
}
