/*
 * Matter-Base — Security Module
 *
 * Créditos:
 * Hecho por Lournyx Matterssmith [Lou-Nyx].
 */

pub mod authenticated_provider;
pub mod encryption;
pub mod json_provider_replay_store;
pub mod key_manager;
pub mod key_provider;
pub mod provider_authenticator;
pub mod provider_binding_store;
pub mod provider_identity;
pub mod provider_replay_store;

pub use authenticated_provider::AuthenticatedProvider;

pub use encryption::{
    decrypt, decrypt_with_manager, encrypt, encrypt_with_manager, validate_envelope,
    EncryptedEnvelope,
};

pub use json_provider_replay_store::JsonProviderAssertionReplayStore;
pub use key_manager::KeyManager;

pub use key_provider::{create_provider_binding_proof, BoundKeyProvider, KeyProvider};

pub use provider_authenticator::{ProviderAssertion, ProviderAuthenticator};

pub use provider_binding_store::{ProviderBindingResolver, ProviderBindingStore};

pub use provider_identity::{ProviderAccessPolicy, ProviderIdentity, ProviderPermission};

pub use provider_replay_store::{
    InMemoryProviderAssertionReplayStore, ProviderAssertionReplayStore,
    SqliteProviderAssertionReplayStore,
};
