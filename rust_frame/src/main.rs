/* A package must contain at least one crate (binary or library).
 It can only contain one library crate, but can contain multiple binary crates.
*/
use rust_frame::dataframe::dataframe_build::{Column, DataFrame};

//use crate::dataframe::dataframe_build::*;//Column; // include the crate's dataframe module and the DataFrame struct from it
// use crate::dataframe::dataframe_build::ColumnType;
// use crate::dataframe::dataframe_build::DataFrame;
//use crate::dataframe_methods::*;

fn main() {
    let numbers = Column::new("Numbers", vec![1_i64, 2, 3]);
    println!("Numbers column: {:?}", &numbers);
    let decimals = Column::new("Decimals", vec![1.0_f64, 2.0, 1.22]);

    // Make a column of numbers
    // let col = Column {
    //     name: String::from("Numbers"),
    //     col_type: ColumnType::Integers(vec![1, 2, 3, 4, 5]),
    // };

    // println!("Column name: {}", col.name);
    // println!("Column type: {:?}", col.col_type);

    // Make a column of strings
    // let str_col = Column {
    //     name: String::from("Strings"),
    //     col_type: ColumnType::Text(vec!["a".to_string(), "c".to_string(), "free".to_string()])
    // };

    // println!("String column name: {}", str_col.name);
    // println!("String column type: {:?}", str_col.col_type);

    // let df = DataFrame {
    //     columns: vec![col, str_col]
    // };

    // println!("Dataframe: {:?}", df);

    // match DataFrame::new_data_frame(vec![col, str_col]) {
    //     Ok(df) => println!("Constructed Dataframe: {:?}", df),
    //     Err(error) => eprintln!("Could not construct DataFrame: {}", error),
    // }

    // Empty data frame
    // match DataFrame::new_data_frame(vec![
    //    // Column { name: "empty".into(), col_type: ColumnType::Integers(vec![]) }
    // ]) {    
    //     Ok(df) => println!("Constructed Dataframe: {:?}", df),
    //     Err(error) => eprintln!("Could not construct DataFrame: {}", error),
    // }


    // Legit dataframe with values
    // let df: DataFrame = match DataFrame::new_data_frame(vec![
    //     Column { name: "Ints".into(), col_type: ColumnType::Integers(vec![1, 2, 3]) },
    //     Column { name: "Text".into(), col_type: ColumnType::Text(vec!["a".into(), "b".into(), "c".into()]) }
    // ]) {    
    //     Ok(dataframe) => dataframe,//println!("Constructed Dataframe: {:?}", df),
    //     Err(error) => {
    //         eprintln!("Could not construct DataFrame: {}", error);
    //         return;
    //     }
    // };

    // println!("Dataframe: {:?}", df);

    let empty_df = match DataFrame::new_data_frame(vec![]) {
        Ok(dataframe) => dataframe,
        Err(error) => {
            eprintln!("Could not construct empty DataFrame: {}", error);
            return;
        }
    };

    println!("Empty dataframe: {:?}", &empty_df);
    println!("Empty dataframe column count: {}", &empty_df.column_count());
    println!("Empty dataframec col names: {:?}", &empty_df.column_names());

    // Without error checking defined in main
    let df = DataFrame::new_data_frame(vec![
        Column::new("Numbers_1", vec![1_i64, 2, 3]),
        Column::new("Text", vec!["a".to_string(), "b".to_string(), "c".to_string()])
    ]);

    let mut df = match df {
    Ok(dataframe) => dataframe,
    Err(error) => {
        eprintln!("Could not construct DataFrame: {}", error);
        return;
    }
    };

    //let x = df.add_column(decimals);

    if let Err(error) = df.add_column(decimals) {
        eprintln!("Could not add column: {}", error);
    }

    println!("Dataframe column 0: {:?}", &df.columns[0]);
    println!("Dataframe column 1: {:?}", &df.columns[1]);
    println!("Dataframe column 2: {:?}", &df.columns[2]);
    //println!("Dataframe column 3: {:?}", &df.columns[3]);

    println!("Dataframe column count: {}", df.column_count());

    println!("Dataframe column names: {:?}", df.column_names());

    println!("{}", std::any::type_name_of_val(&df));

    // match df {
    //     Ok(dataframe) => println!("Dataframe columns: {:?}", dataframe.columns),
    //     Err(error) => eprintln!("Could not construct DataFrame: {}", error),
    // }
    
// with an error
    // Without error checking defined in main
    // let df = DataFrame::new_data_frame(vec![
    //     Column {
    //         name: "Ints".into(),
    //         col_type: ColumnType::Integers(vec![1, 2, 3]),
    //     },
    //     Column {
    //         name: "Text".into(),
    //         col_type: ColumnType::Text(vec!["a".into(), "b".into(), "c".into()]),
    //     },
    // ]);

    // df.columns.push(Column {
    //     name: "New Column".into(),
    //     col_type: ColumnType::Integers(vec![4, 5, 6]),
    // });

    // match df {
    //     Ok(dataframe) => println!("Dataframe columns: {:?}", dataframe.columns),
    //     Err(error) => eprintln!("Could not construct DataFrame: {}", error),
    // }
    


}
    