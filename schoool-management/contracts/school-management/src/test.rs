#![cfg(test)]

use soroban_sdk::{testutils::Address as _, token, Address, Env, String};

use crate::{
    school_management::{SchoolManagement, SchoolManagementClient},
    storage::Class,
};

fn create_token_contract<'a>(
    env: &Env,
    admin: Address,
) -> (Address, token::StellarAssetClient<'a>) {
    let contract_id = env.register_stellar_asset_contract_v2(admin.clone());
    (
        contract_id.address(),
        token::StellarAssetClient::new(env, &contract_id.address()),
    )
}

struct SetUpResult<'a> {
    env: Env,
    client: SchoolManagementClient<'a>,
    admin: Address,
    student_wallet: Address,
    usdc_asset: Address,
    token_client: token::StellarAssetClient<'a>,
}

fn setup<'a>() -> SetUpResult<'a> {
    let env = Env::default();

    env.mock_all_auths();

    let admin = Address::generate(&env);

    let (usdc_asset, token_client) = create_token_contract(&env, admin.clone());

    let contract_id = env.register(SchoolManagement, (&admin, &usdc_asset));

    let client = SchoolManagementClient::new(&env, &contract_id);

    let student_wallet = Address::generate(&env);

    SetUpResult {
        env,
        client,
        admin,
        student_wallet,
        usdc_asset,
        token_client,
    }
}

#[test]
fn test_register_student() {
    let setup_result = setup();

    let name = String::from_str(&setup_result.env, "Sib");

    let class_name = Class::College;

    let registration_result =
        setup_result
            .client
            .register_student(&setup_result.student_wallet, &name, &class_name);

    assert_eq!(registration_result, 1);
}

#[test]
fn test_update_student_class() {
    let setup_result = setup();
    let name = String::from_str(&setup_result.env, "Sib");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::Grade);

    // Initial class is Grade. Update to HighSchool by Admin (mock_all_auths handles this)
    let admin = setup_result.client.get_admin(); // I should add a getter for admin if needed, but and setup() knows it.
    // Wait, the client doesn't have get_admin yet. but I can use the admin address from setup.
}

#[test]
fn test_get_student() {
    let setup_result = setup();

    let name = String::from_str(&setup_result.env, "Sib");

    let class_name = Class::College;

    setup_result
        .client
        .register_student(&setup_result.student_wallet, &name, &class_name);

    let student_id = 1;

    let result = setup_result.client.get_student(&student_id);

    assert_eq!(result.student_id, 1);
    assert_eq!(result.name, name);
}

#[test]
fn test_make_payment() {
    let setup_result = setup();

    let name = String::from_str(&setup_result.env, "Sib");

    let class_name = Class::College;

    setup_result
        .client
        .register_student(&setup_result.student_wallet, &name, &class_name);

    let student_id = 1;

    let amount = 1_000_000i128;

    setup_result
        .token_client
        .mint(&setup_result.student_wallet, &amount);

    let result = setup_result.client.try_make_payment(&student_id, &amount);

    assert!(result.is_ok());

    let student = setup_result.client.get_student(&student_id);

    assert_eq!(student.total_paid, amount);
}

#[test]
fn test_update_student_class() {
    let setup_result = setup();
    let name = String::from_str(&setup_result.env, "Sib");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::Grade);

    setup_result.client.update_student_class(&setup_result.admin, &student_id, &Class::HighSchool);

    let student = setup_result.client.get_student(&student_id);
    match student.class_name {
        Class::HighSchool => {}
        _ => panic!("Class update failed"),
    }
}

#[test]
fn test_get_payment_history() {
    let setup_result = setup();
    let name = String::from_str(&setup_result.env, "Sib");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::College);

    let amount1 = 500i128;
    let amount2 = 300i128;

    setup_result.token_client.mint(&setup_result.student_wallet, &(amount1 + amount2));
    setup_result.client.make_payment(&student_id, &amount1);
    setup_result.client.make_payment(&student_id, &amount2);

    let history = setup_result.client.get_payment_history(&student_id);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(0).unwrap().amount, amount1);
    assert_eq!(history.get(1).unwrap().amount, amount2);
}

#[test]
fn test_remove_student() {
    let setup_result = setup();
    let name = String::from_str(&setup_result.env, "Sib");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::Grade);

    setup_result.client.remove_student(&student_id);

    // Try to get student should panic or re-register
    let res = setup_result.client.try_get_student(&student_id);
    assert!(res.is_err());
}

#[test]
fn test_rbac_teacher() {
    let setup_result = setup();
    let teacher = Address::generate(&setup_result.env);
    let name = String::from_str(&setup_result.env, "Student");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::Grade);

    // Set teacher
    setup_result.client.set_teacher(&teacher, &true);

    // Teacher updates class
    setup_result.client.update_student_class(&teacher, &student_id, &Class::College);

    let student = setup_result.client.get_student(&student_id);
    match student.class_name {
        Class::College => {}
        _ => panic!("Teacher failed to update class"),
    }
}

#[test]
fn test_class_fees_and_balance() {
    let setup_result = setup();
    let name = String::from_str(&setup_result.env, "Sib");
    let student_id = setup_result.client.register_student(&setup_result.student_wallet, &name, &Class::College);

    let fee = 1000i128;
    setup_result.client.set_class_fee(&Class::College, &fee);

    let initial_balance = setup_result.client.get_student_balance(&student_id);
    assert_eq!(initial_balance, fee);

    let payment = 400i128;
    setup_result.token_client.mint(&setup_result.student_wallet, &payment);
    setup_result.client.make_payment(&student_id, &payment);

    let final_balance = setup_result.client.get_student_balance(&student_id);
    assert_eq!(final_balance, fee - payment);
}

#[test]
fn test_pause_circuit_breaker() {
    let setup_result = setup();
    setup_result.client.set_pause(&true);

    let name = String::from_str(&setup_result.env, "Sib");
    let res = setup_result.client.try_register_student(&setup_result.student_wallet, &name, &Class::Grade);
    
    // Should return ContractPaused error
    assert!(res.is_err());
}

#[test]
fn test_bulk_register() {
    let setup_result = setup();
    use soroban_sdk::vec;
    
    let s1_wallet = Address::generate(&setup_result.env);
    let s1_name = String::from_str(&setup_result.env, "S1");
    
    let s2_wallet = Address::generate(&setup_result.env);
    let s2_name = String::from_str(&setup_result.env, "S2");

    let students = vec![&setup_result.env, 
        (s1_wallet, s1_name.clone(), Class::Grade), 
        (s2_wallet, s2_name.clone(), Class::HighSchool)
    ];

    let ids = setup_result.client.bulk_register(&setup_result.admin, &students);
    assert_eq!(ids.len(), 2);
    assert_eq!(ids.get(0).unwrap(), 1);
    assert_eq!(ids.get(1).unwrap(), 2);

    let student1 = setup_result.client.get_student(&1);
    assert_eq!(student1.name, s1_name);
}
