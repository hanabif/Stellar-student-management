use soroban_sdk::{contractevent, Address};
use crate::storage::Class;

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentEvent {
    #[topic]
    pub wallet_address: Address,
    pub student_id: u64,
    pub amount: u32,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StudentClassUpdatedEvent {
    #[topic]
    pub student_id: u64,
    pub old_class: Class,
    pub new_class: Class,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StudentRemovedEvent {
    #[topic]
    pub student_id: u64,
}
