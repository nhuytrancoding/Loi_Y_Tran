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