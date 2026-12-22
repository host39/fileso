//! Which servers to believe: those a certificate authority vouches for, and the one a person
//! accepted by its fingerprint.

use std::sync::{Arc, Mutex, PoisonError};

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use sha2::{Digest, Sha256};

use crate::failure::{Failure, Identity};
use crate::remote::Outcome;

/// Android keeps its authorities in files that `rustls-native-certs` does not look for.
const ANDROID: [&str; 2] = [
    "/apex/com.android.conscrypt/cacerts",
    "/system/etc/security/cacerts",
];
const ANDROID_ADDED: &str = "/data/misc/user/0/cacerts-added";

/// The certificate authorities of this machine. Reads files, so call it once.
pub fn roots() -> Arc<RootCertStore> {
    let mut store = RootCertStore::empty();
    let system = ANDROID
        .into_iter()
        .find(|path| std::fs::read_dir(path).is_ok_and(|mut entries| entries.next().is_some()));
    let folders = system.map(|path| [path, ANDROID_ADDED]);
    let loaded = match folders {
        None => vec![rustls_native_certs::load_native_certs()],
        Some(folders) => folders
            .into_iter()
            .map(|path| rustls_native_certs::load_certs_from_paths(None, Some(path.as_ref())))
            .collect(),
    };
    for result in loaded {
        store.add_parsable_certificates(result.certs);
    }
    if store.is_empty() {
        tracing::warn!("remote.tls.no-authorities");
    }
    Arc::new(store)
}

/// Checks one server. It remembers what the server showed, because TLS only reports that the
/// check failed.
#[derive(Debug)]
pub struct Trust {
    pinned: Option<String>,
    authorities: Option<Arc<WebPkiServerVerifier>>,
    provider: Arc<CryptoProvider>,
    refused: Mutex<Option<Identity>>,
}

impl Trust {
    /// `pinned` is the fingerprint a person accepted.
    pub fn new(pinned: Option<String>, roots: Arc<RootCertStore>) -> Arc<Self> {
        let provider = Arc::new(aws_lc_rs::default_provider());
        // Fails only without any authority. Then a fingerprint is the only way.
        let authorities =
            WebPkiServerVerifier::builder_with_provider(roots, provider.clone()).build();
        Arc::new(Self {
            pinned,
            authorities: authorities.ok(),
            provider,
            refused: Mutex::new(None),
        })
    }

    pub fn config(self: &Arc<Self>) -> Outcome<ClientConfig> {
        let config = ClientConfig::builder_with_provider(self.provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(Failure::unreachable)?
            .dangerous()
            .with_custom_certificate_verifier(self.clone())
            .with_no_client_auth();
        Ok(config)
    }

    /// `other`, or that the server is not trusted when that was the reason.
    pub fn explain(&self, other: Failure) -> Failure {
        let refused = self.refused.lock().unwrap_or_else(PoisonError::into_inner);
        match refused.as_ref() {
            Some(identity) => Failure::NotTrusted(identity.clone()),
            None => other,
        }
    }
}

impl ServerCertVerifier for Trust {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let fingerprint = fingerprint(end_entity);
        let vouched = match &self.authorities {
            _ if self.pinned.as_ref() == Some(&fingerprint) => Ok(ServerCertVerified::assertion()),
            Some(authorities) => authorities.verify_server_cert(
                end_entity,
                intermediates,
                server_name,
                ocsp_response,
                now,
            ),
            None => Err(rustls::CertificateError::UnknownIssuer.into()),
        };
        let refused = vouched.is_err().then(|| Identity {
            fingerprint,
            changed: self.pinned.is_some(),
        });
        *self.refused.lock().unwrap_or_else(PoisonError::into_inner) = refused;
        vouched
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        rustls::crypto::verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn fingerprint(certificate: &CertificateDer<'_>) -> String {
    let digest = Sha256::digest(certificate.as_ref());
    let pairs: Vec<_> = digest.iter().map(|byte| format!("{byte:02X}")).collect();
    pairs.join(":")
}
