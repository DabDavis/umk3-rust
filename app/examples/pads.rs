//! Lists the game controllers gilrs sees, then prints their events for 5 s.

fn main() {
    let mut g = match gilrs::Gilrs::new() {
        Ok(g) => g,
        Err(e) => return eprintln!("gilrs: {e}"),
    };
    for (id, p) in g.gamepads() {
        println!("{id}: {} (connected: {})", p.name(), p.is_connected());
    }
    let t = std::time::Instant::now();
    while t.elapsed().as_secs() < 5 {
        while let Some(e) = g.next_event() {
            println!("{}: {:?}", e.id, e.event);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
