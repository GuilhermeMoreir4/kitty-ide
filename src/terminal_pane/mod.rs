use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};

pub struct TerminalPane {
    parser: vt100::Parser,
    writer: Box<dyn Write + Send>,
    receiver: Receiver<Vec<u8>>,
    pub cols: u16,
    pub rows: u16,
}

impl TerminalPane {
    pub fn new(cols: u16, rows: u16) -> Result<Self, Box<dyn std::error::Error>> {
        use portable_pty::{native_pty_system, CommandBuilder, PtySize};

        let pty_system = native_pty_system();
        let pair = pty_system.openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "bash".to_string());
        let cmd = CommandBuilder::new(shell);
        pair.slave.spawn_command(cmd)?;

        let mut reader = pair.master.try_clone_reader()?;
        let (tx, rx) = channel::<Vec<u8>>();

        std::thread::spawn(move || {
            let mut buf = [0u8; 4096];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(buf[..n].to_vec()).is_err() {
                            break;
                        }
                    }
                }
            }
        });

        let writer = pair.master.take_writer()?;

        Ok(Self {
            parser: vt100::Parser::new(rows, cols, 0),
            writer,
            receiver: rx,
            cols,
            rows,
        })
    }

    pub fn process_pending(&mut self) {
        while let Ok(bytes) = self.receiver.try_recv() {
            self.parser.process(&bytes);
        }
    }

    pub fn write_input(&mut self, input: &[u8]) {
        let _ = self.writer.write_all(input);
    }

    pub fn screen(&self) -> &vt100::Screen {
        self.parser.screen()
    }
}
