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

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TeacherSetEvent {
    #[topic]
    pub teacher: Address,
    pub is_authorized: bool,
}

#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeeUpdatedEvent {
    #[topic]
    pub class: Class,
    pub new_fee: i128,
}
