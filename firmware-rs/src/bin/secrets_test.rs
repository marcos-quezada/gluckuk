#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use embassy_executor::Spawner;
use panic_probe as _;

#[embassy_executor::main(executor = "embassy_rp::executor::Executor", entry = "cortex_m_rt::entry")]
async fn main(_spawner: Spawner) {
    let _p = embassy_rp::init(Default::default());
    info!("SSID resolved at build time: {}", env!("WIFI_SSID"));
    info!("password length at build time: {}", env!("WIFI_SSID").len());
    loop {}
}
