use crate::dataframe::dataframe_build::DataFrame;

impl DataFrame {
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }
}