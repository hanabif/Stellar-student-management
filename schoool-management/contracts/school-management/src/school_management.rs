use core::panic;

use soroban_sdk::{contract, contractimpl, token, Address, Env, String, Vec};

use crate::{
    error::ContractError,
    events::{
        FeeUpdatedEvent, PaymentEvent, StudentClassUpdatedEvent, StudentRemovedEvent,
        TeacherSetEvent,
    },
    storage::{Class, DataKey, Payment, StudentDetails},
};

#[contract]
pub struct SchoolManagement;

#[contractimpl]
impl SchoolManagement {
    pub fn __constructor(env: &Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("The contract is already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::StudentCount, &0u64);
        env.storage().instance().set(&DataKey::IsPaused, &false);
    }

    fn check_admin(env: &Env) -> Result<Address, ContractError> {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        Ok(admin)
    }

    fn check_teacher_or_admin(env: &Env, user: &Address) -> bool {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        if user == &admin {
            return true;
        }
        env.storage()
            .instance()
            .get(&DataKey::Teacher(user.clone()))
            .unwrap_or(false)
    }

    fn ensure_not_paused(env: &Env) -> Result<(), ContractError> {
        if env.storage().instance().get(&DataKey::IsPaused).unwrap_or(false) {
            return Err(ContractError::ContractPaused);
        }
        Ok(())
    }

    pub fn set_teacher(env: &Env, teacher: Address, is_authorized: bool) -> Result<(), ContractError> {
        Self::check_admin(env)?;
        env.storage().instance().set(&DataKey::Teacher(teacher.clone()), &is_authorized);
        TeacherSetEvent { teacher, is_authorized }.publish(env);
        Ok(())
    }

    pub fn set_class_fee(env: &Env, class: Class, fee: i128) -> Result<(), ContractError> {
        Self::check_admin(env)?;
        env.storage().instance().set(&DataKey::ClassFee(class.clone()), &fee);
        FeeUpdatedEvent { class, new_fee: fee }.publish(env);
        Ok(())
    }

    pub fn set_pause(env: &Env, paused: bool) -> Result<(), ContractError> {
        Self::check_admin(env)?;
        env.storage().instance().set(&DataKey::IsPaused, &paused);
        Ok(())
    }

    pub fn register_student(
        env: &Env,
        student_wallet: Address,
        name: String,
        class_name: Class,
    ) -> Result<u64, ContractError> {
        Self::ensure_not_paused(env)?;
        student_wallet.require_auth();

        let mut count = env
            .storage()
            .instance()
            .get(&DataKey::StudentCount)
            .unwrap();

        count += 1;

        let student = StudentDetails {
            student_id: count,
            name,
            wallet_address: student_wallet,
            class_name,
            total_paid: 0,
            is_registered: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Student(count), &student);

        let payments: Vec<Payment> = Vec::new(env);

        env.storage()
            .persistent()
            .set(&DataKey::StudentPayments(count), &payments);

        env.storage().instance().set(&DataKey::StudentCount, &count);

        Ok(count)
    }

    pub fn bulk_register(
        env: &Env,
        admin: Address,
        students: Vec<(Address, String, Class)>,
    ) -> Result<Vec<u64>, ContractError> {
        Self::ensure_not_paused(env)?;
        admin.require_auth();

        let mut count = env
            .storage()
            .instance()
            .get(&DataKey::StudentCount)
            .unwrap();
        let mut ids = Vec::new(env);

        for student_info in students.iter() {
            let (wallet, name, class) = student_info;
            count += 1;

            let student = StudentDetails {
                student_id: count,
                name,
                wallet_address: wallet.clone(),
                class_name: class,
                total_paid: 0,
                is_registered: true,
            };

            env.storage()
                .persistent()
                .set(&DataKey::Student(count), &student);

            let payments: Vec<Payment> = Vec::new(env);
            env.storage()
                .persistent()
                .set(&DataKey::StudentPayments(count), &payments);

            ids.push_back(count);
        }

        env.storage().instance().set(&DataKey::StudentCount, &count);
        Ok(ids)
    }

    pub fn get_student(env: &Env, student_id: u64) -> StudentDetails {
        env.storage()
            .persistent()
            .get(&DataKey::Student(student_id))
            .unwrap()
    }

    pub fn make_payment(env: &Env, student_id: u64, amount: i128) -> Result<(), ContractError> {
        Self::ensure_not_paused(env)?;
        if amount <= 0 {
            return Err(ContractError::InsufficientFunds);
        }

        let mut student: StudentDetails = Self::get_student(env, student_id);

        student.wallet_address.require_auth();

        let school_admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();

        let token_address = env.storage().instance().get(&DataKey::Token).unwrap();

        let token_client = token::Client::new(env, &token_address);

        token_client.transfer(&student.wallet_address, &school_admin, &amount);

        student.total_paid += amount;

        let mut payments: Vec<Payment> = env
            .storage()
            .persistent()
            .get(&DataKey::StudentPayments(student_id))
            .unwrap();

        let payment = Payment {
            student_id,
            amount,
            timestamp: env.ledger().timestamp(),
        };

        payments.push_back(payment);

        env.storage()
            .persistent()
            .set(&DataKey::StudentPayments(student_id), &payments);

        env.storage()
            .persistent()
            .set(&DataKey::Student(student_id), &student);

        PaymentEvent {
            wallet_address: student.wallet_address,
            student_id,
            amount: amount.try_into().unwrap(),
        }
        .publish(env);

        Ok(())
    }

    pub fn update_student_class(
        env: &Env,
        caller: Address,
        student_id: u64,
        new_class: Class,
    ) -> Result<(), ContractError> {
        Self::ensure_not_paused(env)?;
        caller.require_auth();

        if !Self::check_teacher_or_admin(env, &caller) {
            return Err(ContractError::NotAuthorized);
        }

        let mut student: StudentDetails = Self::get_student(env, student_id);
        let old_class = student.class_name.clone();
        student.class_name = new_class.clone();

        env.storage()
            .persistent()
            .set(&DataKey::Student(student_id), &student);

        StudentClassUpdatedEvent {
            student_id,
            old_class,
            new_class,
        }
        .publish(env);
        Ok(())
    }

    pub fn get_payment_history(env: &Env, student_id: u64) -> Vec<Payment> {
        env.storage()
            .persistent()
            .get(&DataKey::StudentPayments(student_id))
            .unwrap_or(Vec::new(env))
    }

    pub fn get_student_balance(env: &Env, student_id: u64) -> i128 {
        let student: StudentDetails = Self::get_student(env, student_id);
        let fee: i128 = env
            .storage()
            .instance()
            .get(&DataKey::ClassFee(student.class_name))
            .unwrap_or(0);

        fee - student.total_paid
    }

    pub fn remove_student(env: &Env, student_id: u64) -> Result<(), ContractError> {
        Self::check_admin(env)?;

        if !env.storage().persistent().has(&DataKey::Student(student_id)) {
            return Err(ContractError::StudentNotFound);
        }

        env.storage().persistent().remove(&DataKey::Student(student_id));
        env.storage()
            .persistent()
            .remove(&DataKey::StudentPayments(student_id));

        StudentRemovedEvent { student_id }.publish(env);

        Ok(())
    }
}
