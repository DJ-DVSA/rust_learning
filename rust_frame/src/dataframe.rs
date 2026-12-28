// Packages contain crates, crates contain modules. The dataframe module
// is within the dataframe crate

pub mod dataframe_build { // public module named dataframe
    // enum of column types
    #[derive(Debug)]
    pub enum ColumnType {
        Integers(Vec<i64>), // Integers is a variant representing a column of integer values containing a vector of i64
        Floats(Vec<f64>), // Floats is a variant representing a column of floating-point values containing a vector of f64
        Text(Vec<String>), // Text is a variant representing a column of text values containing a vector of String
        Booleans(Vec<bool>) // Bolleans is a variant representing a column of boolean values containing a vector of bool
    }

    // Implement methods for ColumnType
    impl ColumnType {
        // Method to get the length of the column (number of elements) 
        pub fn len(&self) -> usize { // need a give a reference to stop method consuming the column it belongs to
            match self { // match used against different enum types
                ColumnType::Integers(values) => values.len(),
                ColumnType::Floats(values) => values.len(),
                ColumnType::Text(values) => values.len(),
                ColumnType::Booleans(values) => values.len(),
            }
        }
    }

    #[derive(Debug)]
    pub struct Column {
        pub name: String,
        pub col_type: ColumnType,
    }

    #[derive(Debug)]
    pub struct DataFrame{

        // Data frame should have a vector of Columns
        pub columns: Vec<Column>,
        
    }

    impl DataFrame {
        pub fn new_data_frame(columns: Vec<Column>) -> Result<Self, String> {
            // Check that all columns have the same length
            if let Some(first) = columns.first() { // some returns the first column of the vector if it exists
                let expected = first.col_type.len(); // returns lenght of column using by matching the enum
                for column in &columns[1..] { // loops through all other columns to check length matches original
                    let actual = column.col_type.len();
                    if actual != expected {
                        return Err(format!(
                            "Column {:?} has length {}, expected {}",
                            column.name, actual, expected
                        ));
                    }
                }
            }

            // Check for missing values
            
            // If all ok return the result containing the new data frame
            Ok(Self { columns })
        }

        // Adds a column, but checks that its length matches the existing columns. Push part only runs if the length is correct.
        pub fn add_column(&mut self, column: Column) -> Result<(), String> {
            if let Some(first) = self.columns.first() {
                let expected = first.col_type.len();
                let actual = column.col_type.len();

                if actual != expected {
                    return Err(format!(
                        "Column {:?} has length {}, expected {}",
                        column.name, actual, expected
                    ));
                }
            }

            self.columns.push(column);
            Ok(())
        }
        

        // }

        // Return the names of all columns in the data frame
        // pub fn column_names(&self) -> Vec<String> {
        //     self.columns.iter().map(|col| col.name.clone()).collect()
        // }

        // Return the number of columns in the data frame

        // Return the number of rows in the data frame (assuming all columns have the same length)

    } 
}  

#[cfg(test)]
mod tests { // private module testing the DataFrame functionality
    //use super::*;
    use super::dataframe_build::{Column, ColumnType, DataFrame};

    #[test]
    fn accepts_columns_of_different_types_with_equal_lengths() {
        let columns = vec![
            Column { name: "integers".into(), col_type: ColumnType::Integers(vec![1, 2]) },
            Column { name: "floats".into(), col_type: ColumnType::Floats(vec![1.0, 2.0]) },
            Column { name: "text".into(), col_type: ColumnType::Text(vec!["a".into(), "b".into()]) },
            Column { name: "booleans".into(), col_type: ColumnType::Booleans(vec![true, false]) },
        ];

        assert!(DataFrame::new_data_frame(columns).is_ok());
    }

    #[test]
    fn rejects_a_column_with_a_different_length() {
        let columns = vec![
            Column { name: "first".into(), col_type: ColumnType::Integers(vec![1, 2]) },
            Column { name: "second".into(), col_type: ColumnType::Text(vec!["a".into(), "b".into()]) },
            Column { name: "short".into(), col_type: ColumnType::Booleans(vec![true]) },
        ];

        let error = DataFrame::new_data_frame(columns).unwrap_err();
        assert_eq!(error, "Column \"short\" has length 1, expected 2");
    }

    #[test]
    fn accepts_empty_dataframes_and_empty_columns() {
        assert!(DataFrame::new_data_frame(vec![]).is_ok());
        let columns = vec![
            Column { name: "empty".into(), col_type: ColumnType::Integers(vec![]) },
            Column { name: "also empty".into(), col_type: ColumnType::Text(vec![]) },
        ];
        assert!(DataFrame::new_data_frame(columns).is_ok());
    }
}