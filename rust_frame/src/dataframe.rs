// enum of column types
#[derive(Debug)]
pub enum ColumnType {
    Integers(Vec<i64>), // Integers is a variant representing a column of integer values containing a vector of i64
    Floats(Vec<f64>), // Floats is a variant representing a column of floating-point values containing a vector of f64
    Text(Vec<String>), // Text is a variant representing a column of text values containing a vector of String
    Booleans(Vec<bool>) // Bolleans is a variant representing a column of boolean values containing a vector of bool
}

pub struct Column {
    pub name: String,
    pub col_type: ColumnType,
}

pub struct DataFrame{

    // 
    
}