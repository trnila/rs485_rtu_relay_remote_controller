use embassy_rp::{gpio::Output, uart::BufferedUart};
use embassy_time::Timer;
use embedded_io_async::Write;
use modbus_core::{
    Coils, Request, RequestPdu,
    rtu::{Header, RequestAdu, client::encode_request},
};

const MODULES: usize = 2;
const COILS_PER_SLAVE: usize = 8;

pub struct RTURelays {
    uart: BufferedUart,
    rts: Output<'static>,
}

impl RTURelays {
    pub async fn new(uart: BufferedUart, rts: Output<'static>) -> Self {
        let mut relays = Self { uart, rts };
        for slave in 0..MODULES {
            relays.multi_turn_off(slave as u8).await;
        }
        relays
    }

    pub async fn set_coil(&mut self, slave: u8, coil: u16, state: bool) {
        let req = RequestAdu {
            hdr: Header { slave },
            pdu: RequestPdu(Request::WriteSingleCoil(coil, state)),
        };
        self.send(req).await
    }

    pub async fn multi_turn_off(&mut self, slave: u8) {
        let states = [false; COILS_PER_SLAVE];
        let mut buf = [0u8; (COILS_PER_SLAVE + 8) / 8];
        let req = RequestAdu {
            hdr: Header { slave },
            pdu: RequestPdu(Request::WriteMultipleCoils(
                0,
                Coils::from_bools(&states, &mut buf).unwrap(),
            )),
        };
        self.send(req).await
    }

    async fn send<'s>(&mut self, request: RequestAdu<'s>) {
        let mut buf = [0u8; 128];
        let x = encode_request(request, &mut buf).unwrap();

        self.rts.set_high();
        Timer::after_millis(10).await;
        self.uart.write_all(&buf[..x]).await.unwrap();
        Timer::after_millis(10).await;
        self.rts.set_low();
    }
}
