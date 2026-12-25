//! A mouse for a screen that has none, for scripts/drive.sh.  Reads lines:
//! "move X Y", "down BUTTON", "up BUTTON", "wheel STEPS"; the arguments are the size of the screen.
use std::io::BufRead;
use wayland_client::{globals::{registry_queue_init, GlobalListContents}, protocol::{wl_pointer::{Axis, AxisSource, ButtonState}, wl_registry, wl_seat::WlSeat}, Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::{zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1 as Manager, zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1 as Pointer};

struct Nothing;
macro_rules! ignore { ($($t:ty, $d:ty);*) => { $(impl Dispatch<$t, $d> for Nothing { fn event(_: &mut Self, _: &$t, _: <$t as wayland_client::Proxy>::Event, _: &$d, _: &Connection, _: &QueueHandle<Self>) {} })* } }
ignore!(wl_registry::WlRegistry, GlobalListContents; WlSeat, (); Manager, (); Pointer, ());

fn main() {
    let size: Vec<u32> = std::env::args().skip(1).map(|a| a.parse().expect("a size")).collect();
    let conn = Connection::connect_to_env().expect("a wayland screen");
    let (globals, mut queue) = registry_queue_init::<Nothing>(&conn).expect("its globals");
    let hand = queue.handle();
    let seat: WlSeat = globals.bind(&hand, 1..=1, ()).expect("a seat");
    let manager: Manager = globals.bind(&hand, 1..=2, ()).expect("virtual pointers");
    let mouse = manager.create_virtual_pointer(Some(&seat), &hand, ());
    let begun = std::time::Instant::now();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let w: Vec<&str> = line.split_whitespace().collect();
        let (n, now) = (|i: usize| w.get(i).and_then(|n| n.parse::<f64>().ok()).unwrap_or(0.0), begun.elapsed().as_millis() as u32);
        match w.first().copied() {
            Some("move") => mouse.motion_absolute(now, n(1) as u32, n(2) as u32, size[0], size[1]),
            Some("down") => mouse.button(now, n(1) as u32, ButtonState::Pressed),
            Some("up") => mouse.button(now, n(1) as u32, ButtonState::Released),
            Some("wheel") => { mouse.axis_source(AxisSource::Wheel); mouse.axis_discrete(now, Axis::VerticalScroll, 15.0 * n(1), n(1) as i32) }
            _ => continue,
        }
        mouse.frame();
        queue.roundtrip(&mut Nothing).expect("the screen is there");
    }
}
