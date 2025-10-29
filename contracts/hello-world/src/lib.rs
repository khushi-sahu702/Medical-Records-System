#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, String, Vec};

// Structure to store medical record information
#[contracttype]
#[derive(Clone)]
pub struct MedicalRecord {
    pub record_id: u64,
    pub patient_address: Address,
    pub doctor_address: Address,
    pub record_hash: String,        // IPFS hash or encrypted data hash
    pub diagnosis: String,
    pub timestamp: u64,
    pub is_active: bool,
}

// Mapping for storing records
#[contracttype]
pub enum RecordBook {
    Record(u64)
}

// Structure to track access permissions
#[contracttype]
#[derive(Clone)]
pub struct AccessControl {
    pub patient: Address,
    pub authorized_viewer: Address,
    pub can_view: bool,
}

// Mapping for access control
#[contracttype]
pub enum AccessBook {
    Access(Address, Address)  // (patient, viewer)
}

#[contract]
pub struct MedicalRecordsContract;

#[contractimpl]
impl MedicalRecordsContract {

    // Function to create a new medical record
    pub fn create_record(
        env: Env, 
        patient: Address,
        doctor: Address,
        record_hash: String,
        diagnosis: String
    ) -> u64 {
        // Verify that the doctor is calling this function
        doctor.require_auth();
        
        // Generate unique record ID
        let record_id: u64 = env.storage()
            .instance()
            .get(&RecordBook::Record(0))
            .unwrap_or(0) + 1;
        
        let timestamp = env.ledger().timestamp();
        
        let new_record = MedicalRecord {
            record_id: record_id.clone(),
            patient_address: patient.clone(),
            doctor_address: doctor.clone(),
            record_hash,
            diagnosis,
            timestamp,
            is_active: true,
        };
        
        // Store the record
        env.storage()
            .instance()
            .set(&RecordBook::Record(record_id), &new_record);
        
        // Update counter
        env.storage()
            .instance()
            .set(&RecordBook::Record(0), &record_id);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Medical Record Created with ID: {}", record_id);
        
        record_id
    }

    // Function to grant access to view medical records
    pub fn grant_access(
        env: Env,
        patient: Address,
        authorized_viewer: Address
    ) {
        // Verify patient authorization
        patient.require_auth();
        
        let access = AccessControl {
            patient: patient.clone(),
            authorized_viewer: authorized_viewer.clone(),
            can_view: true,
        };
        
        env.storage()
            .instance()
            .set(&AccessBook::Access(patient.clone(), authorized_viewer.clone()), &access);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Access granted to viewer");
    }

    // Function to view a medical record (with access control)
    pub fn view_record(
        env: Env,
        record_id: u64,
        viewer: Address
    ) -> MedicalRecord {
        viewer.require_auth();
        
        let record: MedicalRecord = env.storage()
            .instance()
            .get(&RecordBook::Record(record_id))
            .unwrap_or(MedicalRecord {
                record_id: 0,
                patient_address: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                doctor_address: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                record_hash: String::from_str(&env, "Not_Found"),
                diagnosis: String::from_str(&env, "Not_Found"),
                timestamp: 0,
                is_active: false,
            });
        
        // Check if viewer is patient, doctor, or authorized
        let is_patient = record.patient_address == viewer;
        let is_doctor = record.doctor_address == viewer;
        let has_access: bool = env.storage()
            .instance()
            .get(&AccessBook::Access(record.patient_address.clone(), viewer.clone()))
            .map(|access: AccessControl| access.can_view)
            .unwrap_or(false);
        
        if !is_patient && !is_doctor && !has_access {
            panic!("Unauthorized access to medical record");
        }
        
        log!(&env, "Record viewed by authorized user");
        record
    }

    // Function to revoke access
    pub fn revoke_access(
        env: Env,
        patient: Address,
        viewer: Address
    ) {
        patient.require_auth();
        
        let mut access: AccessControl = env.storage()
            .instance()
            .get(&AccessBook::Access(patient.clone(), viewer.clone()))
            .unwrap_or(AccessControl {
                patient: patient.clone(),
                authorized_viewer: viewer.clone(),
                can_view: false,
            });
        
        access.can_view = false;
        
        env.storage()
            .instance()
            .set(&AccessBook::Access(patient.clone(), viewer.clone()), &access);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Access revoked from viewer");
    }
}

mod test;
