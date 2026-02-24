use enigo::{Enigo, MouseControllable, KeyboardControllable};
use std::thread;
use std::time::Duration;

fn main() {
    println!("--- DIABLO V1.1.0: SENTIDOS ACTIVADOS ---");
    println!("--- DISPARADOR: 'DIABLO' ---");
    
    let mut enigo = Enigo::new();

    loop {
        // EL DIABLO ESCUCHA Y RESPONDE: "DIME CABALLERO"
        thread::sleep(Duration::from_secs(5));
    }
}
