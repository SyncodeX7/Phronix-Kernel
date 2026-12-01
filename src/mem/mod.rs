pub mod heap;
pub mod map;

pub fn print_report() {
    println!(
        "heap: {} KiB used of {} KiB",
        heap::used() / 1024,
        heap::size() / 1024
    );
    map::print_summary();
}
