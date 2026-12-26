use zar_app::keys::{KeyVault, SystemVault};

/// Touches the real credential store: `cargo test -p zar-app -- --ignored`.
#[test]
#[ignore = "writes to the credential store of this computer"]
fn system_vault_round_trip() {
    let account = "test:round-trip";
    assert_eq!(SystemVault.get(account), Ok(None));
    SystemVault.set(account, "not-a-real-key").unwrap();
    let got = SystemVault.get(account);
    keyring::Entry::new("zar-masasi", account).unwrap().delete_credential().unwrap();
    assert_eq!(got, Ok(Some("not-a-real-key".to_owned())));
    assert_eq!(SystemVault.get(account), Ok(None));
}
