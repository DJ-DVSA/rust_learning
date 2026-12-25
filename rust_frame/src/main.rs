/* A package must contain at least one crate (binary or library).
 It can only contain one library crate, but can contain multiple binary crates.
*/

mod dataframe; // include the dataframe module (which is the dataframe.rs file but could be a folder containing a mod.rs file)

use crate::dataframe::Column; // include the crate's dataframe module and the DataFrame struct from it
use crate::dataframe::ColumnType;

fn main() {
    println!("Hello, world!");

    let col = Column {
        name: String::from("Numbers"),
        col_type: ColumnType::Integers(vec![1, 2, 3, 4, 5]),
    };

    println!("Column name: {}", col.name);
    println!("Column type: {:?}", col.col_type);

}
