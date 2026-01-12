use core::array::from_fn;

use debouncr::Edge;
use embassy_rp::gpio::{Flex, Level, Pull};
use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, channel::Sender};
use embassy_time::{Duration, Timer};

pub struct KeyPress(pub u8);

#[embassy_executor::task]
pub async fn keypad(
    mut rows: [Flex<'static>; 4],
    mut cols: [Flex<'static>; 4],
    tx: Sender<'static, ThreadModeRawMutex, KeyPress, 16>,
) {
    let mut digits: [_; 16] = from_fn(|_| debouncr::debounce_4(false));
    let row_delay = Duration::from_millis(1);
    let scan_delay =
        Duration::from_millis((10 - row_delay.as_millis() as usize * rows.len()) as u64);

    // pre-configure pins
    for row in rows.iter_mut() {
        row.set_low();
        for col in cols.iter_mut() {
            col.set_pull(Pull::Up);
            col.set_as_input();
        }
    }

    loop {
        for (l_idx, row) in rows.iter_mut().enumerate() {
            row.set_as_output();
            for (r_idx, col) in cols.iter_mut().enumerate() {
                let key = l_idx * 4 + r_idx;

                if let Some(Edge::Rising) = digits[key].update(col.get_level() == Level::Low) {
                    tx.send(KeyPress(key as u8)).await;
                    log::info!("{key} pressed");
                }
            }
            row.set_as_input();
            Timer::after(row_delay).await;
        }
        Timer::after(scan_delay).await;
    }
}
