# School Management Soroban Project

This project implements a simple school management system on the Soroban blockchain. It allows for the management of students, teachers, classes, and school fee payments.

## Project Description

The School Management smart contract provides a decentralized way to handle key administrative tasks for a school. The contract defines roles for an admin and teachers, and allows for the registration of students, setting of class fees, and processing of fee payments.

### Features

- **Administrator Control**: A designated admin account has full control over the contract, including pausing the contract, adding/removing teachers, and setting class fees.
- **Teacher Roles**: Teachers can be authorized by the admin to perform specific actions.
- **Student Registration**: Students can be registered with their name, wallet address, and assigned to a class.
- **Fee Management**: The admin can set the school fees for each class.
- **Fee Payments**: Students (or their guardians) can pay their school fees using the contract. The contract tracks the total amount paid by each student.
- **Pausable Contract**: The admin can pause the contract in case of emergencies, preventing most state-changing operations.
- **Event Logging**: The contract emits events for important actions such as student registration, fee payments, and administrative changes.

## How to Run

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup)

### Build the Contract

Navigate to the contract's directory and build the contract to Wasm:

```bash
cd contracts/school-management
soroban contract build
```

### Deploy the Contract

Deploy the contract to the test network. You will need a funded account for this.

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/school_management.wasm \
  --source <YOUR_ACCOUNT> \
  --network testnet
```

Replace `<YOUR_ACCOUNT>` with your secret key. This will return a contract ID.

### Deployed Contract

The contract has been deployed to the testnet with the following details:

- **Contract ID:** `CCPYVLZJ2ZXGMUJGX4LJC46WTATY7KPY6K3HYJT532WL4YV55JMZ2P55`
- **Transaction:** [https://stellar.expert/explorer/testnet/tx/d3c6792b12b3008b5cd37e6987f35670aff4723151677a02293d906e6226e028](https://stellar.expert/explorer/testnet/tx/d3c6792b12b3008b5cd37e6987f35670aff4723151677a02293d906e6226e028)
- **Stellar Laboratory:** [https://lab.stellar.org/r/testnet/contract/CCPYVLZJ2ZXGMUJGX4LJC46WTATY7KPY6K3HYJT532WL4YV55JMZ2P55](https://lab.stellar.org/r/testnet/contract/CCPYVLZJ2ZXGMUJGX4LJC46WTATY7KPY6K3HYJT532WL4YV55JMZ2P55)

### Interact with the Contract

You can interact with the contract using the `soroban contract invoke` command.

**Example: Initialize the contract**

After deploying, you need to initialize it with an admin address and a token address.

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_ACCOUNT> \
  --network testnet \
  -- \
  __constructor \
  --admin <ADMIN_ADDRESS> \
  --token <TOKEN_ADDRESS>
```

**Example: Register a student**

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <STUDENT_ACCOUNT> \
  --network testnet \
  -- \
  register_student \
  --student_wallet <STUDENT_WALLET_ADDRESS> \
  --name "John Doe" \
  --class_name 'Grade1'
```

## Design Decisions

- **`soroban-sdk`**: The contract is built using the `soroban-sdk`, which provides the necessary tools and abstractions for developing smart contracts on the Soroban platform.
- **Storage Management**: The `DataKey` enum is used to organize and manage the contract's storage, ensuring that data is stored in a structured and predictable way. This makes the contract easier to read and maintain.
- **Access Control**: The contract implements a simple role-based access control system with an admin and teachers. The `check_admin` and `check_teacher_or_admin` functions are used to enforce these permissions.
- **Events**: The contract emits events for significant state changes. This allows off-chain services to monitor the contract's activity and react to events.
- **Pausable**: A pause mechanism is included to allow the admin to halt critical functions in case of a bug or an attack, providing a layer of security.
- **Error Handling**: The `ContractError` enum defines a set of custom errors, providing clear feedback to users when an operation fails.

