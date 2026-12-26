//! CurseDelete's application-specific licensing configuration -- the one
//! place that decides product identity, which signing keys and algorithms
//! this build trusts, where licences live, which licensing server to use,
//! and which features each edition enables. `cursdel-license` supplies
//! the product-agnostic mechanics; `cursdel-cli` consumes the result.
//!
//! The deletion engine (`cursdel-core`) never consumes this crate: raw
//! deletion speed and the core capabilities (adaptive/manual workers,
//! `--force` remediation, retention, filters, dry-run, JSON output,
//! `--kill-locks`) are identical in every edition. Commercial-use rights,
//! deployment scale, and support are licensing terms, not runtime checks.

use cursdel_license::http::{HttpLicenseService, InsecureUrl};
use cursdel_license::service::UnconfiguredService;
use cursdel_license::{
    Edition, LicenseLocations, LicensePolicy, LicenseService, ProductIdentity, SignatureAlgorithm,
    StorageNames, TrustedKey, TrustedKeySet,
};

pub const PRODUCT_ID: &str = "cursedelete";

/// The licensed major version is this build's own Cargo major version.
pub fn major_version() -> u32 {
    env!("CARGO_PKG_VERSION_MAJOR")
        .parse()
        .expect("Cargo major version is numeric")
}

/// Every algorithm the library supports is permitted. Narrow this (e.g.
/// to ECDSA-P256-SHA256 only) for a build that must accept FIPS-approved
/// algorithms exclusively.
pub const ALLOWED_ALGORITHMS: &[SignatureAlgorithm] = &[
    SignatureAlgorithm::Ed25519,
    SignatureAlgorithm::EcdsaP256Sha256,
    SignatureAlgorithm::MlDsa65,
];

/// Public keys this v2 build trusts: `(keyId, algorithm, base64url public
/// key)`, exactly as the licensing server publishes them (its private keys
/// never leave the server). Add a key before the server is allowed to
/// issue CurseDelete v2 licences with it; keep it for as long as licences
/// it signed must keep working. See `docs/LICENSING-SERVER-BRIEF.md` §7.
///
/// The server signs every licence with both 2026 keys. One valid signature
/// is enough.
const TRUSTED_KEYS: &[(&str, SignatureAlgorithm, &str)] = &[
    (
        "repass-ed25519-2026",
        SignatureAlgorithm::Ed25519,
        "UDeRFxt4Z7QewX6b0Bukp6PpczX3_8pPyrCXzaaHQoM",
    ),
    (
        "repass-mldsa65-2026",
        SignatureAlgorithm::MlDsa65,
        "bud9yL0Q4Zv59nf_MSxOEIl3hFS1VCHT_wtUcCTaCJAjvisgdFFAFLQzhYg79dV0XwT92DXdxOWuvbBXlpnxbb5GpZxuL9xGAELCl5S1BTX5WybrDgBiUanfrLuvjZpqdrrHDBT1fU-I7lZWDWfJIonfiHYSVulhd4jCNCNav9EyKRVfZ2SdgRQY1gPtO0iCwXVT6RFkk-u218Xw7QLkuk17nUOmbw-RgTNisGDl7lNbVQEm-XGt6JjwHbZr30FuoFPVoQeaHO4MV78HVROtiXbVAi0eCmFBvFPQaavSzKXkTi4SWjae66gJxJFLEjZ6cBIz2C74IirXt6SAlbI4QA7NZYxZWJsr0cYjfwzEeslT__3f5aJgvY4qeJEPvmhzF-pRPYt_IIy_SijdN8dsNgg4tCGfNgUE71MC88RFrEgNV7i31HpcEaCw9CdNPQdaAoo9QRb0cNw6EmtPnWL11YPgdPugX4eUGbjbghgzn2FImftXqNdNDOAJ4CbceNWL9GsMZgKfBH56yGJ1hrw5duqwMIpA-OeEBMhp_BtIn6dfZ7CRmefsmVBJeU6K94LoBq512VKH8SdxD3XIVqtmcv0oSjNNeT_Zzjj2kMhA_frcl3H3DQUD1OR87kiIBcQX4RGVOEsBdx9Z-Kudbh2ECgp4j1mO0PObVOaDjaFPDu4Ar0FsaofdE5sbcp8UxpPRd4QKyR1skIgpFmsTfIDSZNMhtXWhepLsob1imamry1cyG4QmO_LYY0me8CRkJEZmNsVHQNx0okOXwFPvW1pIK53NoRwKhiBgM8aKjguxHRXdAovfoyyBLznMy-bvIU8wDXBxjQvziPgFOiiN3t7bU_BUraPR2aj3Hm_VzxEmZmlySLgQwrqp2gnU6GxV9MLGdoBi0KEmgRKOUriDbvbwzvezPl-KS_kHLuQGPvXdMRuLNbw0BftN4wawKNBo85xZ-GNOLATukD5aVgY6FbUFDe1NISuejZmAf1k-lQmAv9_sWWV1W5xvg8EVeeH1xJYhvE-tnF7BTC1c9tv9z8_WqBAv-1IkyuB3YgMuWSxy_MsTwkszbAOvtOpisj7vUdCypn954oox7xaSyF59cg9UNZPhQDMQxrCDNlXUYOaX0iyo9jlA12rQBiQEwX2uLodlDt23otshSLvxYdWueQ88wK7DNciR7Y38CKMQlUIrcBiIGqrvsOtNPXNCU8AeYQPmz1IFmvFPckPSLhsy40Kuca4zSw8ivnu8N5NwAhIyvG5NO3QBUN3WdchjVDkKjVlrtYv-OAu7k3qwl0hlJQC517z9rmPXMlavAikelf-112asx-ecKgLmVjVVDyYd55-psLyR3ix_KXgfNngoV7uR88X8jnbL6ZilR9GC-45Gcpb8m8nNBQgXPIHRs8j05T2bj3MfEWtn6YLXB3Jva6D5lBCaZ75EsK4ZppKe5t7UfLqed7tboOr2C_pQ1MSKA15yzNeYPia5ECZhSRVEOsNYFqZz8LKaAvH83TstuQUdvu9CGV2I8OMr1F7vBSUppMgsWfFrqY5gCc_n_Jo5qutNbUjhCQoKFjE3OwDd_0BawJq4McI0C_LbBxbwT2WUDRvQ4OnTiJYxsvl9F8TW2SHmZgfeBiiHZy2EIipHboW-vJcVwgUtiM8GSPkqijwQ9815pShLB-GUrHFkdghbkkcoTeCBxFWOEM17YlvsAu56AKj2MIRhxo-s35zuFCc08kvGONbBBJmQVhqRdJpREyotduFjl2DDXT_Ub9X01F0YThVMUJXxPTyNWa5DeKfQ7M_EZ_gPAQNklVfo6hggPJ91ER9qwyKpewSBKS0HdOVqgGvhZRJnDMnZ18kevOo_NPe5NLB9-IuAdoXKvv7ubgfasrfAAl5d2RJIzU59U43y7P9mZG-SKsgzyPur9gtMXIgwYG8fwkMGwNLsjWEk30LRKPvz9w8_Z-xPs8fmOq6O5EwPmZ7czoapg0_8QPGvqzgI217JQGCSAS0anNsgBwhn_mHDQYroS4jYDMpQBIB7JL7NO4NgFhB7efm0nUArbPmzqBeF_L1zA6csYoHxvczG2wgoig5Se4f6veCr0xJzcVY6hLkKkcDKI538IMX7l-V_AtgUk4w5KFWj4F6c4SiyldZLQCFA9wM3nv6BmkQhfufUGYrOtjxQZ8MyLH7x5AnLRMyJU1iJj6Y0gBBY5sTo8-E2oUT5GUIo_X873WfT2DYARmQRabuJ1rdzgdwOOs5Bm_myUoCEc_rCBnjCDTDIrntgSXUjNHRAohMNl6HrJRBQ4Cdvo6tpUHg7usHkkIqGvyoYKGwt0tFLoN64Lpsrt4MLgt7ZVC1O0Iz8L2gZlNXddVCFv4CQEGmsxbx5GmNdgtfNddxv6GN_tfgqHB-uk3tkHWXqtxv4MB4Y1liagvw7-DGwarULA5Hjy_a-SbvRIpibLNHJLjzyZc1F1qn1Atuzgth66UuxmHb8RwbYkYNBUaqY5SYs8tMKaEldcohVJSucIUBzR46ZvdR-oblyvMUNqGOhay_06UsrTgDWf3iL5YHIuy3Jn5CogKp7AL0m2co67KjQ2bm2oPnAINt9G_NiJWnYy07Hm7PV48hRpDc",
    ),
];

pub const STORAGE: StorageNames = StorageNames {
    vendor: "RePassCloud",
    app: "CurseDelete",
    unix_app: "cursedelete",
    license_file_env: "CURSDEL_LICENSE_FILE",
    license_dir_env: "CURSDEL_LICENSE_DIR",
};

/// Namespace for the hashed Business device id (see
/// `cursdel_license::device`). Changing it changes every device id.
pub const DEVICE_NAMESPACE: &str = "CurseDelete.DeviceIdentity.v1";

/// Runtime override for the licensing server URL. A default can be baked
/// in at build time by setting the same variable when compiling.
pub const SERVER_URL_ENV: &str = "CURSDEL_LICENSE_SERVER_URL";

pub fn trusted_keys() -> TrustedKeySet {
    let keys = TRUSTED_KEYS
        .iter()
        .map(|(id, alg, key)| {
            TrustedKey::from_base64url(*id, *alg, key).expect("embedded public key is valid")
        })
        .collect();
    TrustedKeySet::new(keys).expect("embedded key ids are unique")
}

pub fn product() -> ProductIdentity {
    ProductIdentity {
        product_id: PRODUCT_ID.to_string(),
        major_version: major_version(),
    }
}

/// CurseDelete activates Business online once and then works offline
/// indefinitely: activation certificates carry their own expiry if the
/// server sets one, but there is no local refresh deadline. Portal
/// deactivation therefore takes effect on this device only at its next
/// successful `license renew` (see `docs/LICENSING.md`).
pub fn license_policy() -> LicensePolicy {
    LicensePolicy {
        product: product(),
        trusted_keys: trusted_keys(),
        allowed_algorithms: ALLOWED_ALGORITHMS.to_vec(),
        business_offline_limit: None,
    }
}

pub fn locations() -> LicenseLocations {
    LicenseLocations::for_app(&STORAGE, major_version())
}

/// The licensing server client: the runtime `CURSDEL_LICENSE_SERVER_URL`,
/// else a URL baked in at build time, else none (offline licensing still
/// works; online commands report that no server is configured).
pub fn service() -> Result<Box<dyn LicenseService>, InsecureUrl> {
    // Empty at either level means "unset".
    let non_empty = |u: &str| !u.trim().is_empty();
    let url = std::env::var(SERVER_URL_ENV)
        .ok()
        .filter(|u| non_empty(u))
        .or_else(|| {
            option_env!("CURSDEL_LICENSE_SERVER_URL")
                .filter(|u| non_empty(u))
                .map(str::to_string)
        });
    Ok(match url {
        Some(url) => Box::new(HttpLicenseService::new(&url)?),
        None => Box::new(UnconfiguredService),
    })
}

/// Features whose availability depends on the edition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    /// `--close-remote-locks`: administratively closing remote SMB opens
    /// on a Windows file server.
    CloseRemoteLocks,
}

impl Feature {
    pub const ALL: [Feature; 1] = [Feature::CloseRemoteLocks];

    pub fn name(self) -> &'static str {
        match self {
            Feature::CloseRemoteLocks => "--close-remote-locks",
        }
    }

    /// The edition feature table. Registered Community currently unlocks
    /// nothing beyond unregistered Community.
    pub fn is_enabled(self, edition: Edition) -> bool {
        match self {
            Feature::CloseRemoteLocks => matches!(edition, Edition::Business | Edition::Enterprise),
        }
    }

    pub fn editions(self) -> Vec<Edition> {
        Edition::ALL
            .into_iter()
            .filter(|e| self.is_enabled(*e))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_version_matches_the_crate_version() {
        assert_eq!(
            major_version().to_string(),
            env!("CARGO_PKG_VERSION").split('.').next().unwrap()
        );
    }

    #[test]
    fn embedded_trusted_keys_are_valid_and_unique() {
        // Panics if any embedded key is malformed or duplicated.
        let keys = trusted_keys();
        for key in keys.iter() {
            assert!(ALLOWED_ALGORITHMS.contains(&key.algorithm()));
        }
    }

    /// Dropping or renaming one of these would make this build reject
    /// licences customers already hold.
    #[test]
    fn trusts_the_2026_production_keys() {
        let keys: Vec<_> = TRUSTED_KEYS
            .iter()
            .map(|(id, alg, _)| (*id, *alg))
            .collect();
        for expected in [
            ("repass-ed25519-2026", SignatureAlgorithm::Ed25519),
            ("repass-mldsa65-2026", SignatureAlgorithm::MlDsa65),
        ] {
            assert!(keys.contains(&expected), "missing {expected:?}");
        }
    }

    #[test]
    fn close_remote_locks_is_business_and_enterprise_only() {
        assert_eq!(
            Feature::CloseRemoteLocks.editions(),
            vec![Edition::Business, Edition::Enterprise]
        );
    }

    #[test]
    fn every_feature_is_enabled_for_enterprise() {
        for f in Feature::ALL {
            assert!(f.is_enabled(Edition::Enterprise), "{}", f.name());
        }
    }

    #[test]
    fn community_has_no_gated_features() {
        for f in Feature::ALL {
            assert!(!f.is_enabled(Edition::Community), "{}", f.name());
        }
    }
}
