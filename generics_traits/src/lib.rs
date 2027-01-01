// 
pub struct Dog {
    pub type_name: String,
    pub sound: String
}

pub struct Cat {
    pub type_name: String,
    pub sound: String
}
    
pub struct Rabbit {
        pub type_name: String
    }


// trait for animals 'speaking'
// This trait defines a common behavior for animals to 'speak' their sound.
pub trait Speak {
    fn speak(&self) -> String {
        format!("Animal doesn't make a sound")
    }
}

// implementation of speak trait function for dog and cat
impl Speak for Dog {

    fn speak(&self) -> String {
        format!("{} says {}", self.type_name, self.sound)
    }

}

impl Speak for Cat {

    fn speak(&self) -> String {
        format!("{} says {}", self.type_name, self.sound)
    }

}

impl Speak for Rabbit {}