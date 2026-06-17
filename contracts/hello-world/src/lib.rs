#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Certificate {
    pub id: u64,
    pub student_name: String,
    pub student_id: String,
    pub course_name: String,
    pub issue_date: String,
    pub hash: String,
    pub issuer: Address,
    pub timestamp: u64,
    pub valid: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateMintedEvent {
    pub certificate_id: u64,
    pub student_name: String,
    pub hash: String,
    pub issuer: Address,
}

#[contract]
pub struct CertificateContract;

#[contractimpl]
impl CertificateContract {
    pub fn init(env: Env, admin: Address) {
        env.storage().instance().set(&"admin", &admin);
    }

    pub fn mint(
        env: Env,
        student_name: String,
        student_id: String,
        course_name: String,
        issue_date: String,
        hash: String,
    ) -> u64 {
        let admin: Address = env.storage().instance().get(&"admin").unwrap();
        admin.require_auth();

        let next_id: u64 = env
            .storage()
            .instance()
            .get(&"next_id")
            .unwrap_or(0);
        let cert_id = next_id + 1;

     
        let existing: Option<u64> = env.storage().instance().get(&("hash_map", hash.clone()));
        if existing.is_some() {
            panic!("Certificate with this hash already exists");
        }

        let cert = Certificate {
            id: cert_id,
            student_name: student_name.clone(),
            student_id: student_id.clone(),
            course_name: course_name.clone(),
            issue_date: issue_date.clone(),
            hash: hash.clone(),
            issuer: admin.clone(),
            timestamp: env.ledger().timestamp(),
            valid: true,
        };

        
        env.storage().instance().set(&("cert", cert_id), &cert);
        env.storage().instance().set(&("hash_map", hash.clone()), &cert_id);
        env.storage().instance().set(&"next_id", &cert_id);

        
        env.events().publish(
            ("CertificateMinted", cert_id),
            CertificateMintedEvent {
                certificate_id: cert_id,
                student_name: student_name.clone(),
                hash: hash.clone(),
                issuer: admin.clone(),
            },
        );

        cert_id
    }

    pub fn get_certificate(env: Env, id: u64) -> Option<Certificate> {
        env.storage().instance().get(&("cert", id))
    }

    pub fn get_certificate_by_hash(env: Env, hash: String) -> Option<Certificate> {
        let id: u64 = env.storage().instance().get(&("hash_map", hash.clone()))?;
        env.storage().instance().get(&("cert", id))
    }

    pub fn verify(env: Env, hash: String) -> bool {
        match env.storage().instance().get::<_, u64>(&("hash_map", hash.clone())) {
            Some(id) => {
                match env.storage().instance().get::<_, Certificate>(&("cert", id)) {
                    Some(cert) => cert.valid,
                    None => false,
                }
            }
            None => false,
        }
    }

    pub fn revoke(env: Env, hash: String) -> bool {
        let admin: Address = env.storage().instance().get(&"admin").unwrap();
        admin.require_auth();

        
        if let Some(id) = env.storage().instance().get::<_, u64>(&("hash_map", hash.clone())) {
            let mut cert: Certificate = env.storage().instance().get(&("cert", id)).unwrap();
            cert.valid = false;
            env.storage().instance().set(&("cert", id), &cert);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{Env, String};

    #[test]
    fn test_mint_and_verify() {
        let env = Env::default();
        let admin = Address::generate(&env);
        let student_name = String::from_str(&env, "Nguyen Van A");
        let student_id = String::from_str(&env, "SV20240001");
        let course_name = String::from_str(&env, "Blockchain Fundamentals");
        let issue_date = String::from_str(&env, "2026-06-17");
        let hash = String::from_str(&env, "abc123def456");

        
        CertificateContract::init(env.clone(), admin.clone());

        
        let cert_id = CertificateContract::mint(
            env.clone(),
            student_name.clone(),
            student_id.clone(),
            course_name.clone(),
            issue_date.clone(),
            hash.clone(),
        );

        assert_eq!(cert_id, 1);

        
        let result = CertificateContract::verify(env.clone(), hash.clone());
        assert!(result);

       
        let cert = CertificateContract::get_certificate_by_hash(env.clone(), hash.clone());
        assert!(cert.is_some());
        assert_eq!(cert.unwrap().student_name, student_name);

        let revoked = CertificateContract::revoke(env.clone(), hash.clone());
        assert!(revoked);
        let result_after_revoke = CertificateContract::verify(env.clone(), hash.clone());
        assert!(!result_after_revoke);
    }
}