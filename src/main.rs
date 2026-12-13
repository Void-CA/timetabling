pub mod activity;
pub mod helpers;
pub mod placement;
pub mod prelude;
pub mod temporal;

use crate::helpers::ulsa;

fn main() {
    let day = ulsa().build();

    for block in &day {
        println!("{block}");
    }
}
