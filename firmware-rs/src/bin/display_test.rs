#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::SPI0;
use embassy_rp::pwm::{Config as PwmConfig, Pwm};
use embassy_rp::spi::{Blocking, Config as SpiConfig, Spi};
use embassy_time::Timer;
use panic_probe as _;

const SCREEN_W: u16 = 320;
const SCREEN_H: u16 = 240;

struct St7789<'d> {
    spi: Spi<'d, SPI0, Blocking>,
    cs: Output<'d>,
    dc: Output<'d>,
}

impl<'d> St7789<'d> {
    fn write_cmd(&mut self, cmd: u8) {
        self.cs.set_low();
        self.dc.set_low();
        self.spi.blocking_write(&[cmd]).unwrap();
        self.cs.set_high();
    }

    fn write_data(&mut self, data: &[u8]) {
        self.cs.set_low();
        self.dc.set_high();
        self.spi.blocking_write(data).unwrap();
        self.cs.set_high();
    }

    fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) {
        let caset = [(x0 >> 8) as u8, (x0 & 0xFF) as u8, (x1 >> 8) as u8, (x1 & 0xFF) as u8];
        let raset = [(y0 >> 8) as u8, (y0 & 0xFF) as u8, (y1 >> 8) as u8, (y1 & 0xFF) as u8];

        self.write_cmd(0x2A); // CASET
        self.write_data(&caset);
        self.write_cmd(0x2B); // RASET
        self.write_data(&raset);
        self.write_cmd(0x2C); // RAMWR
    }

    fn fill_rect(&mut self, x: u16, y: u16, w: u16, h: u16, color565: u16) {
        self.set_window(x, y, x + w - 1, y + h - 1);

        let px = [(color565 >> 8) as u8, (color565 & 0xFF) as u8];
        self.cs.set_low();
        self.dc.set_high();
        for _ in 0..(w as u32 * h as u32) {
            self.spi.blocking_write(&px).unwrap();
        }
        self.cs.set_high();
    }

    fn init(&mut self) {
        self.write_cmd(0x01); // SWRESET
        embassy_time::block_for(embassy_time::Duration::from_millis(150));
        self.write_cmd(0x11); // SLPOUT
        embassy_time::block_for(embassy_time::Duration::from_millis(150));

        self.write_cmd(0x3A); // COLMOD
        self.write_data(&[0x05]); // RGB565

        self.write_cmd(0x36); // MADCTL
        self.write_data(&[0x70]); // COL_ORDER | SWAP_XY | SCAN_ORDER

        self.write_cmd(0x21); // INVON -- common requirement for this panel family
        self.write_cmd(0x29); // DISPON
        embassy_time::block_for(embassy_time::Duration::from_millis(50));
    }
}

#[embassy_executor::main(executor = "embassy_rp::executor::Executor", entry = "cortex_m_rt::entry")]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    info!("st7789 display test starting");

    let cs = Output::new(p.PIN_17, Level::High);
    let dc = Output::new(p.PIN_16, Level::Low);

    let mut spi_config = SpiConfig::default();
    spi_config.frequency = 62_500_00;
    let spi = Spi::new_blocking_txonly(p.SPI0, p.PIN_18, p.PIN_19, spi_config);

    let mut display = St7789 { spi, cs, dc };
    display.init();

    // Backlight on GP20, fixed brightness -- matches the original c driver.
    let mut pwm_config = PwmConfig::default();
    pwm_config.top = 255;
    pwm_config.compare_a = 180;
    let _backlight = Pwm::new_output_a(p.PWM_SLICE2, p.PIN_20, pwm_config);

    display.fill_rect(0, 0, SCREEN_W, SCREEN_H, 0x0000); // clear to black
    info!("display cleared to black");

    loop {
        Timer::after_secs(1).await;
    }
}
