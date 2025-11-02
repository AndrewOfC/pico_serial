#![no_std]
#![no_main]
use panic_halt as _;

mod pico_serial;


// The macro for our start-up function
use rp_pico::entry;
use crate::pico_serial::pico_serial;

#[entry]
fn main() -> !
{
    pico_serial();
}