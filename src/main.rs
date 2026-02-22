#![no_std]
#![no_main]

use panic_halt as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();

    let clocks = rcc
        .cfgr
        .use_hse(8.MHz()).sysclk(72.MHz()).pclk1(36.MHz())
        .freeze(&mut flash.acr);

    let mut gpio = dp.GPIOC.split();
    let mut led = gpio.pc13.into_push_pull_output(&mut gpio.crh);
    let delay_cycles = clocks.sysclk().raw() / 8;

    loop {
        led.set_low();
        cortex_m::asm::delay(delay_cycles);
        led.set_high();
        cortex_m::asm::delay(delay_cycles);
    }
}

