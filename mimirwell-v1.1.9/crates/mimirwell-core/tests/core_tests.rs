use mimirwell_core::{Database, GnuCashImportOptions, Split, Transaction};
use rust_decimal::Decimal;
use std::str::FromStr;

#[test]
fn double_entry_and_safe_delete_account() {
    let db = Database::open_in_memory().unwrap();
    db.seed_demo_data().unwrap();

    // Empty leaf account deletes cleanly
    assert!(db.delete_account("empty_temp").is_ok());

    // Parent account with children is blocked
    assert!(db.delete_account("cash").is_err());

    // Account with posted splits is blocked
    assert!(db.delete_account("main_chk").is_err());

    // Unbalanced transaction is rejected
    let bad_tx = Transaction {
        id: "bad-1".into(),
        date: "2026-12-10".into(),
        description: "Unbalanced".into(),
        fitid: None,
        splits: vec![
            Split {
                id: "s1".into(),
                transaction_id: "bad-1".into(),
                account_id: "main_chk".into(),
                account_name: String::new(),
                amount: Decimal::from_str("100.00").unwrap(),
                memo: String::new(),
                reconcile_state: "N".into(),
            },
            Split {
                id: "s2".into(),
                transaction_id: "bad-1".into(),
                account_id: "exp_groc".into(),
                account_name: String::new(),
                amount: Decimal::from_str("-50.00").unwrap(),
                memo: String::new(),
                reconcile_state: "N".into(),
            },
        ],
    };
    assert!(db.insert_transaction(&bad_tx).is_err());
}

#[test]
fn gnucash_xml_skips_hidden_and_closed() {
    let xml = r#"<?xml version="1.0" encoding="utf-8" ?>
    <gnc-v2>
      <gnc:account version="2.0.0">
        <act:name>Root Account</act:name>
        <act:id type="guid">root-1</act:id>
        <act:type>ROOT</act:type>
      </gnc:account>
      <gnc:account version="2.0.0">
        <act:name>Active Checking</act:name>
        <act:id type="guid">chk-1</act:id>
        <act:type>BANK</act:type>
        <act:parent type="guid">root-1</act:parent>
      </gnc:account>
      <gnc:account version="2.0.0">
        <act:name>Old Closed Card</act:name>
        <act:id type="guid">old-1</act:id>
        <act:type>CREDIT</act:type>
        <act:parent type="guid">root-1</act:parent>
        <act:slots>
          <slot>
            <slot:key>hidden</slot:key>
            <slot:value type="string">true</slot:value>
          </slot>
        </act:slots>
      </gnc:account>
    </gnc-v2>"#;

    let tmp = std::env::temp_dir().join("mimirwell_test_hidden.gnucash");
    std::fs::write(&tmp, xml).unwrap();

    let db = Database::open_in_memory().unwrap();
    let res = mimirwell_core::gnucash_import::import_gnucash_file(
        &db,
        &tmp,
        GnuCashImportOptions {
            skip_hidden: true,
            skip_closed: true,
        },
    )
    .unwrap();
    let _ = std::fs::remove_file(&tmp);

    assert_eq!(res.accounts_imported, 1);
    assert_eq!(res.accounts_skipped, 1);
    let accts = db.list_accounts().unwrap();
    assert_eq!(accts.len(), 1);
    assert_eq!(accts[0].name, "Active Checking");
    assert!(accts[0].parent_id.is_none());
}
