pub mod assignment;
pub mod demo;
pub mod prelude;
pub mod temporal;

use crate::demo::ulsa;

fn main() {
    let day = ulsa().build();

    for block in &day {
        println!("{block}");
    }
}
