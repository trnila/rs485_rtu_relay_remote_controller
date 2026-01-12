use embassy_rp::{peripherals::USB, rom_data::reset_to_usb_boot, usb::Driver};
use embassy_usb_logger::ReceiverHandler;

struct RxHandler {}

impl ReceiverHandler for RxHandler {
    async fn handle_data(&self, data: &[u8]) {
        for b in data.iter() {
            if *b == b'R' {
                log::info!("Resetting to bootloader");
                reset_to_usb_boot(0, 0);
            }
        }
    }

    fn new() -> Self {
        RxHandler {}
    }
}

#[embassy_executor::task]
pub async fn logger_task(driver: Driver<'static, USB>) {
    embassy_usb_logger::run!(1024, log::LevelFilter::Info, driver, RxHandler);
}
