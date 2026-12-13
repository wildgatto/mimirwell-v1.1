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

#[test]
fn property_management_and_dynamic_pricing_work_offline() {
    let db = Database::open_in_memory().unwrap();
    let prop = db
        .upsert_property_asset(mimirwell_property::PropertyAsset {
            id: String::new(),
            name: "Sample Residence".into(),
            property_type: "RealEstate".into(),
            identifier: "100 Oak Way".into(),
            purchase_date: "2024-01-01".into(),
            purchase_price: Decimal::from(350_000),
            current_value: Decimal::from(350_000),
            loan_account_id: None,
            asset_account_id: None,
            annual_appreciation_pct: Decimal::new(40, 1),
            annual_tax_cost: Decimal::from(4_200),
            annual_insurance_cost: Decimal::from(1_500),
            annual_maintenance_budget: Decimal::from(3_000),
            metric_value: Some(2000),
            year_built_or_model: Some(2010),
            auto_price_enabled: true,
            pricing_provider: "model".into(),
            last_valued_at: "2025-01-01".into(),
            notes: String::new(),
        })
        .unwrap();

    let updates = db
        .run_dynamic_property_pricing(Some(&prop.id), Some("2026-01-01"), None)
        .unwrap();
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].estimated_value, Decimal::from(364_000));

    let vals = db.list_property_valuations(&prop.id).unwrap();
    assert!(vals.len() >= 2);

    db.add_property_maintenance(mimirwell_property::PropertyMaintenanceLog {
        id: String::new(),
        property_id: prop.id.clone(),
        service_date: "2026-02-01".into(),
        category: "Maintenance".into(),
        description: "Annual inspection".into(),
        cost: Decimal::from(300),
        vendor: "Generic Vendor".into(),
        is_capital_improvement: false,
    })
    .unwrap();

    let sum = db.get_property_summary().unwrap();
    assert_eq!(sum.total_count, 1);
    assert_eq!(sum.total_gross_value, Decimal::from(364_000));
    assert_eq!(sum.total_maintenance_spend, Decimal::from(300));
}

#[test]
fn business_management_crm_quote_invoice_and_ledger_post_work_offline() {
    let db = Database::open_in_memory().unwrap();
    db.seed_demo_data().unwrap();

    let lead = db
        .upsert_biz_lead(mimirwell_business::Lead {
            id: String::new(),
            name: "Sample Prospect".into(),
            company: "Sample Co".into(),
            email: "prospect@example.com".into(),
            phone: String::new(),
            source: "Referral".into(),
            stage: "Proposal".into(),
            estimated_value: Decimal::from(5_000),
            probability_pct: 60,
            expected_close_date: "2026-12-31".into(),
            notes: String::new(),
            converted_customer_id: None,
            created_at: "2026-01-01".into(),
        })
        .unwrap();

    let cust = db.convert_biz_lead_to_customer(&lead.id).unwrap();
    assert_eq!(cust.name, "Sample Prospect");

    let quote = db
        .upsert_biz_quote(mimirwell_business::Quote {
            id: String::new(),
            quote_number: String::new(),
            customer_id: cust.id.clone(),
            customer_name: String::new(),
            title: "Advisory Retainer".into(),
            issue_date: "2026-01-10".into(),
            valid_until: "2026-02-10".into(),
            status: "Sent".into(),
            tax_rate_pct: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            subtotal: Decimal::ZERO,
            tax_amount: Decimal::ZERO,
            total: Decimal::ZERO,
            notes: String::new(),
            items: vec![mimirwell_business::DocumentLineItem {
                id: String::new(),
                description: "Retainer Services".into(),
                quantity: Decimal::from(2),
                unit_price: Decimal::from(1_250),
                line_total: Decimal::ZERO,
            }],
        })
        .unwrap();
    assert_eq!(quote.total, Decimal::from(2_500));

    let inv = db
        .convert_biz_quote_to_invoice(&quote.id, "2026-03-01")
        .unwrap();
    assert_eq!(inv.total, Decimal::from(2_500));

    let paid = db
        .record_biz_invoice_payment(
            &inv.id,
            Decimal::from(2_500),
            "2026-02-15",
            Some("main_chk"),
            Some("inc_parttime"),
        )
        .unwrap();
    assert_eq!(paid.status, "Paid");
    assert_eq!(paid.balance_due, Decimal::ZERO);

    let sum = db.get_business_summary().unwrap();
    assert_eq!(sum.total_customers, 1);
    assert_eq!(sum.total_collected, Decimal::from(2_500));
    assert_eq!(sum.accounts_receivable, Decimal::ZERO);
}

#[test]
fn fidelity_history_and_positions_csv_bom_and_presets_work_offline() {
    let db = Database::open_in_memory().unwrap();
    db.seed_demo_data().unwrap();

    // 1. Fidelity History CSV with leading BOM-only line and trailing disclaimers
    let hist_csv = "\u{feff}\n\nRun Date,Action,Symbol,Description,Type,Price ($),Quantity,Commission ($),Fees ($),Accrued Interest ($),Amount ($),Cash Balance ($),Settlement Date\n12/11/2026,DIVIDEND RECEIVED SAMPLE INDEX (SMPLX) (Cash),SMPLX,SAMPLE INDEX FUND,Cash,\"\",0,\"\",\"\",\"\",202.77,485.81,\"\"\n12/02/2026,YOU BOUGHT SAMPLE BOND (SMPLB) (Cash),SMPLB,SAMPLE BOND FUND,Cash,7.71,104.086,\"\",\"\",\"\",\"-802.5\",0,12/03/2026\n\n\"The data and information in this spreadsheet is provided to you solely for your use.\"\nDate downloaded 12/13/2026 10:45 am\n";
    let hist_path = std::env::temp_dir().join("mimirwell_test_fidelity_hist.csv");
    std::fs::write(&hist_path, hist_csv).unwrap();

    let prev = mimirwell_core::io_ofx_csv::preview_csv_file(&hist_path).unwrap();
    assert_eq!(prev.headers.len(), 13);
    assert_eq!(prev.detected_preset.as_deref(), Some("Fidelity Brokerage History"));
    assert_eq!(prev.csv_kind, "transactions");
    let mapping = prev.suggested_mapping.expect("suggested mapping");
    assert_eq!(mapping.date_col, 0);
    assert_eq!(mapping.amount_col, Some(10));

    let stmt_prev = mimirwell_core::io_ofx_csv::preview_statement_import(
        &db,
        &hist_path,
        "main_chk",
        Some(&mapping),
    )
    .unwrap();
    let _ = std::fs::remove_file(&hist_path);
    assert_eq!(stmt_prev.candidates.len(), 2);
    assert_eq!(stmt_prev.candidates[0].date, "2026-12-11");
    assert_eq!(stmt_prev.candidates[0].amount, Decimal::new(20277, 2));
    assert_eq!(stmt_prev.candidates[1].amount, Decimal::new(-8025, 1));

    // 2. Fidelity Positions CSV with BOM + money market SPAXX** + equity
    let pos_csv = "\u{feff}Account number,Account name,Symbol,Description,Quantity,Last price,Last price change,Current value,Today's gain/loss dollar,Today's gain/loss percent,Total gain/loss dollar,Total gain/loss percent,Percent of account,Cost basis total,Average cost basis,Type\n000000001,TAX-ADVANTAGED,SPAXX**,HELD IN MONEY MARKET,,,,$283.04,,,,,1.05%,,,Cash,\n000000001,TAX-ADVANTAGED,SMPLX,SAMPLE INDEX FUND,470.781,$15.21,-$0.32,$7160.57,--,--,+$135.57,+1.92%,26.62%,$7025.00,$14.92,Cash,\n\n\"Brokerage services disclaimer.\"\n";
    let pos_path = std::env::temp_dir().join("mimirwell_test_fidelity_pos.csv");
    std::fs::write(&pos_path, pos_csv).unwrap();

    let pos_prev = mimirwell_core::io_ofx_csv::preview_csv_file(&pos_path).unwrap();
    assert_eq!(pos_prev.detected_preset.as_deref(), Some("Fidelity Positions"));
    assert_eq!(pos_prev.csv_kind, "positions");

    let pos_res = mimirwell_core::io_ofx_csv::import_positions_csv(&db, &pos_path, "primary_401k").unwrap();
    let _ = std::fs::remove_file(&pos_path);
    assert_eq!(pos_res.imported_count + pos_res.updated_count, 2);

    let installed = mimirwell_core::io_ofx_csv::install_predefined_firm_rules(&db).unwrap();
    assert!(installed >= 1);
}
