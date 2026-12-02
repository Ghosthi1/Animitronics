#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::block::ImageDef;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use panic_halt as _;

/// Tells the RP2350 boot ROM this is a valid program to run.
#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: ImageDef = ImageDef::secure_exe();

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Button input for W,A,S,D to move eye
    let mut up = Output::new(p.PIN_12, Level::Low);
    let mut left = Output::new(p.PIN_15, Level::Low);
    let mut right = Output::new(p.PIN_13, Level::Low);
    let mut down = Output::new(p.PIN_14, Level::Low);

    // Motors

    loop {
        if left.is_set_high(){

        }
    }
}
