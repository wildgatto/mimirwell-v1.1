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
            sub_type: String::new(),
            land_value: rust_decimal::Decimal::ZERO,
            placed_in_service_date: String::new(),
            recovery_period_yrs: rust_decimal::Decimal::new(275, 1),
            mileage_or_hours_unit: String::new(),
            condition_grade: String::new(),
            location_room: String::new(),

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
            transaction_id: None,
            receipt_id: None,
            odometer_or_hours: None,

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

#[test]
fn v180_property_business_rules_sync_and_mobile_work_offline() {
    let mut db = Database::open_in_memory().unwrap();
    db.seed_demo_data().unwrap();

    // 1. Property benchmarks & ledger write-back (SUM(splits) == 0)
    let bms = db.list_property_benchmarks().unwrap();
    assert!(!bms.is_empty());
    let prop = db
        .upsert_property_asset(mimirwell_property::PropertyAsset {
            id: String::new(),
            name: "Test Residence".into(),
            property_type: "RealEstate".into(),
            identifier: "Lot 42".into(),
            purchase_date: "2024-01-01".into(),
            purchase_price: Decimal::from(350_000),
            current_value: Decimal::from(375_000),
            loan_account_id: Some("home_mtg".into()),
            asset_account_id: Some("primary_home".into()),
            annual_appreciation_pct: Decimal::new(35, 1),
            annual_tax_cost: Decimal::ZERO,
            annual_insurance_cost: Decimal::ZERO,
            annual_maintenance_budget: Decimal::ZERO,
            metric_value: None,
            year_built_or_model: None,
            auto_price_enabled: true,
            pricing_provider: "fhfa_index".into(),
            last_valued_at: "2026-12-01".into(),
            notes: String::new(),
            sub_type: String::new(),
            land_value: rust_decimal::Decimal::ZERO,
            placed_in_service_date: String::new(),
            recovery_period_yrs: rust_decimal::Decimal::new(275, 1),
            mileage_or_hours_unit: String::new(),
            condition_grade: String::new(),
            location_room: String::new(),

        })
        .unwrap();
    let sync_msg = db.sync_property_value_to_ledger(&prop.id).unwrap();
    assert!(sync_msg.contains("375000"));
    let all_txs_1 = db.list_all_transactions(None, true, None).unwrap();
    assert!(all_txs_1.iter().all(|t| t.splits.iter().map(|s| s.amount).sum::<Decimal>().is_zero()));

    // 2. Business recurring invoices, HTML print, & P&L
    let cust = db
        .upsert_biz_customer(mimirwell_business::Customer {
            id: String::new(),
            name: "Sample Client".into(),
            company: "Sample Co".into(),
            email: "billing@example.com".into(),
            phone: String::new(),
            address: "100 Commerce Way".into(),
            tax_id: String::new(),
            status: "Active".into(),
            notes: String::new(),
            created_at: "2026-01-01".into(),
        })
        .unwrap();
    let _rec = db
        .upsert_biz_recurring_invoice(mimirwell_business::RecurringInvoice {
            id: String::new(),
            customer_id: cust.id.clone(),
            customer_name: cust.name.clone(),
            title: "Monthly Retainer".into(),
            cadence_days: 30,
            next_issue_date: "2026-12-01".into(),
            tax_rate_pct: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            notes: "Net 30".into(),
            items: vec![mimirwell_business::DocumentLineItem {
                id: String::new(),
                description: "Advisory Retainer".into(),
                quantity: Decimal::from(1),
                unit_price: Decimal::from(1500),
                line_total: Decimal::from(1500),
            }],
            active: true,
            last_generated_date: None,
        })
        .unwrap();
    let generated = db.run_due_biz_recurring_invoices(Some("2026-12-13")).unwrap();
    assert_eq!(generated.len(), 1);
    let html = db
        .render_biz_invoice_html(&generated[0].id, "MimirWell Studio")
        .unwrap();
    assert!(html.contains("Advisory Retainer"));
    assert!(html.contains("$1500.00"));
    let pnl = db.get_business_pnl_report(2026).unwrap();
    assert_eq!(pnl.invoiced_revenue, Decimal::from(1500));

    // 3. Regex + amount range + multi-split paycheck Smart Rule & CSV preview
    db.upsert_smart_rule_full(
        None,
        r"^ACME PAYROLL\s+#\d+$",
        "Acme Payroll",
        "inc_parttime",
        10,
        true,
        Some("1000"),
        Some("10000"),
        &[mimirwell_core::SplitTemplateLine {
            account_id: "exp_util".into(),
            account_name: None,
            percentage: Some(Decimal::from(20)),
            fixed_amount: None,
            memo: "Tax/Deduction Leg".into(),
        }],
    )
    .unwrap();
    let pay_csv = "Date,Description,Amount\n2026-12-12,ACME PAYROLL #42,2000.00\n";
    let pay_path = std::env::temp_dir().join("mimirwell_v180_payroll.csv");
    std::fs::write(&pay_path, pay_csv).unwrap();
    let pay_prev = mimirwell_core::io_ofx_csv::preview_csv_file(&pay_path).unwrap();
    let pay_map = pay_prev.suggested_mapping.expect("suggested csv mapping");
    let prev = mimirwell_core::io_ofx_csv::preview_statement_import(&db, &pay_path, "main_chk", Some(&pay_map)).unwrap();
    let _ = std::fs::remove_file(&pay_path);
    assert_eq!(prev.candidates.len(), 1);
    assert_eq!(prev.candidates[0].suggested_payee.as_deref(), Some("Acme Payroll"));
    assert!(prev.candidates[0].has_split_template);

    let commit_res = db
        .commit_statement_decisions_batch(
            "main_chk",
            "inc_parttime",
            &[mimirwell_core::StatementImportDecision {
                date: "2026-12-12".into(),
                description: "ACME PAYROLL #42".into(),
                amount: Decimal::from(2000),
                memo: String::new(),
                fitid: None,
                action: "import".into(),
                matched_tx_id: None,
                offset_account_id: None,
                create_account_name: None,
                create_account_type: None,
                normalized_payee: None,
                target_account_id: None,
                ticker: None,
                shares: None,
                unit_price: None,
            }],
        )
        .unwrap();
    assert_eq!(commit_res.imported, 1);
    let all_txs_2 = db.list_all_transactions(None, true, None).unwrap();
    assert!(all_txs_2.iter().all(|t| t.splits.iter().map(|s| s.amount).sum::<Decimal>().is_zero()));

    // 4. Household encrypted sync & mobile companion HTML snapshot
    let sync_dir = std::env::temp_dir().join("mimirwell_v180_sync_test");
    let _ = std::fs::remove_dir_all(&sync_dir);
    let manifest = db.push_sync_snapshot(&sync_dir, "SyncPass!23", "TestBox").unwrap();
    assert_eq!(manifest.device_name, "TestBox");
    let inspected = db.inspect_sync_snapshot(&sync_dir).unwrap().expect("manifest");
    assert!(inspected.schema_version >= 24);
    let pull_msg = db.pull_sync_snapshot(&sync_dir, "SyncPass!23").unwrap();
    assert!(pull_msg.contains("Synced from"));
    let _ = std::fs::remove_dir_all(&sync_dir);

    let mob_path = std::env::temp_dir().join("mimirwell_v180_mobile.html");
    db.export_mobile_companion_html(&mob_path).unwrap();
    let mob_html = std::fs::read_to_string(&mob_path).unwrap();
    let _ = std::fs::remove_file(&mob_path);
    assert!(mob_html.contains("MimirWell Read-Only Companion"));
}

#[test]
fn v190_dismiss_alerts_schedule_e_and_ar_aging_work_offline() {
    let db = Database::open_in_memory().unwrap();

    // 1. Dismissed alerts persistence
    let sample_alert = mimirwell_core::models::ActionItem {
        severity: "warning".into(),
        category: "Duplicate Charge?".into(),
        title: "Possible duplicate: Sample Cafe ($12.50)".into(),
        detail: "Posted twice".into(),
        target_hub: "cashflow".into(),
        target_id: Some("acct-1".into()),
    };
    let key = Database::action_alert_key(&sample_alert);
    db.dismiss_action_alert(&key).unwrap();
    assert_eq!(db.list_dismissed_action_alerts().unwrap().len(), 1);
    assert_eq!(db.clear_dismissed_action_alerts().unwrap(), 1);
    assert!(db.list_dismissed_action_alerts().unwrap().is_empty());

    // 2. Property Rental & IRS Schedule E
    let prop = db
        .upsert_property_asset(mimirwell_property::PropertyAsset {
            id: String::new(),
            name: "Rental Duplex A".into(),
            property_type: "RealEstate".into(),
            identifier: "UNIT-A".into(),
            purchase_date: "2023-01-15".into(),
            purchase_price: Decimal::from(320_000),
            current_value: Decimal::from(350_000),
            loan_account_id: None,
            asset_account_id: None,
            annual_appreciation_pct: Decimal::from(3),
            annual_tax_cost: Decimal::from(3600),
            annual_insurance_cost: Decimal::from(1400),
            annual_maintenance_budget: Decimal::from(2400),
            metric_value: None,
            year_built_or_model: Some(1998),
            auto_price_enabled: true,
            pricing_provider: "model".into(),
            last_valued_at: "2026-01-01".into(),
            notes: String::new(),
            sub_type: String::new(),
            land_value: rust_decimal::Decimal::ZERO,
            placed_in_service_date: String::new(),
            recovery_period_yrs: rust_decimal::Decimal::new(275, 1),
            mileage_or_hours_unit: String::new(),
            condition_grade: String::new(),
            location_room: String::new(),

        })
        .unwrap();
    db.add_property_rental_entry(mimirwell_property::PropertyRentalEntry {
        id: String::new(),
        property_id: prop.id.clone(),
        property_name: prop.name.clone(),
        entry_date: "2026-06-01".into(),
        kind: "Income".into(),
        schedule_e_line: "Rents Received".into(),
        amount: Decimal::from(2400),
        description: "June Rent".into(),
            transaction_id: None,
            unit_id: None,
            receipt_id: None,

    })
    .unwrap();
    db.add_property_rental_entry(mimirwell_property::PropertyRentalEntry {
        id: String::new(),
        property_id: prop.id.clone(),
        property_name: prop.name.clone(),
        entry_date: "2026-06-15".into(),
        kind: "Expense".into(),
        schedule_e_line: "Repairs".into(),
        amount: Decimal::from(350),
        description: "Plumbing repair".into(),
            transaction_id: None,
            unit_id: None,
            receipt_id: None,

    })
    .unwrap();
    let sched_e = db.get_schedule_e_report(2026).unwrap();
    assert_eq!(sched_e.total_rents, Decimal::from(2400));
    assert_eq!(sched_e.total_expenses, Decimal::from(350));
    assert_eq!(sched_e.net_rental_income, Decimal::from(2050));

    // 3. Business Partial Payments & AR Aging
    let cust = db
        .upsert_biz_customer(mimirwell_business::Customer {
            id: String::new(),
            name: "Acme Client".into(),
            company: "Acme Corp".into(),
            email: "billing@example.com".into(),
            phone: String::new(),
            address: String::new(),
            tax_id: String::new(),
            status: "Active".into(),
            notes: String::new(),
            created_at: "2026-01-01".into(),
        })
        .unwrap();
    let inv = db
        .upsert_biz_invoice(mimirwell_business::Invoice {
            id: String::new(),
            invoice_number: "INV-190-1".into(),
            customer_id: cust.id.clone(),
            customer_name: cust.name.clone(),
            quote_id: None,
            issue_date: "2026-09-01".into(),
            due_date: "2026-10-01".into(),
            status: "Sent".into(),
            tax_rate_pct: Decimal::ZERO,
            discount_amount: Decimal::ZERO,
            subtotal: Decimal::from(1000),
            tax_amount: Decimal::ZERO,
            total: Decimal::from(1000),
            amount_paid: Decimal::ZERO,
            balance_due: Decimal::from(1000),
            notes: String::new(),
            items: vec![mimirwell_business::DocumentLineItem {
                id: String::new(),
                description: "Consulting".into(),
                quantity: Decimal::ONE,
                unit_price: Decimal::from(1000),
                line_total: Decimal::from(1000),
            }],
        })
        .unwrap();
    let paid_inv = db
        .record_biz_invoice_payment(&inv.id, Decimal::from(400), "2026-10-15", None, None)
        .unwrap();
    assert_eq!(paid_inv.amount_paid, Decimal::from(400));
    assert_eq!(paid_inv.balance_due, Decimal::from(600));
    assert_eq!(db.list_biz_invoice_payments(&inv.id).unwrap().len(), 1);

    let aging = db.get_biz_ar_aging(Some("2026-11-15")).unwrap();
    assert_eq!(aging.total_outstanding, Decimal::from(600));
    assert_eq!(aging.invoices.len(), 1);
    assert_eq!(aging.invoices[0].bucket, "31-60 Days");
}

#[test]
fn v200_positions_reconcile_and_backlog_features_work_offline() {
    let db = Database::open_in_memory().unwrap();
    db.seed_demo_data().unwrap();

    // 1. Positions Reconcile (Fidelity-style CSV with SPAXX**, -- values, CUSIP, disclaimers)
    let pos_csv = "\u{feff}Account number,Account name,Symbol,Description,Quantity,Last price,Last price change,Current value,Today's gain/loss dollar,Today's gain/loss percent,Total gain/loss dollar,Total gain/loss percent,Percent of account,Cost basis total,Average cost basis,Type\n999999999,ROTH IRA,SPAXX**,HELD IN MONEY MARKET,,,,$283.04,,,,,1.05%,,,Cash,\n999999999,ROTH IRA,FZILX,SAMPLE INTL INDEX,470.781,$15.21,-$0.32,$7160.57,--,--,+$135.57,+1.92%,26.62%,$7025.00,$14.92,Cash,\n999999999,ROTH IRA,89157G868,SAMPLE CUSIP CORP,1,--,--,--,--,--,--,--,0.00%,$227.70,$227.70,Cash,\n\n\"The data and information in this spreadsheet is provided to you solely for your use.\"\n\"Date downloaded Dec-13-2026 2:05 p.m ET\"\n";
    let pos_path = std::env::temp_dir().join("mimirwell_v200_reconcile_test.csv");
    std::fs::write(&pos_path, pos_csv).unwrap();

    let prev = mimirwell_core::io_ofx_csv::preview_positions_reconcile(&db, &pos_path, "primary_401k").unwrap();
    assert_eq!(prev.detected_account_number.as_deref(), Some("999999999"));
    assert_eq!(prev.detected_account_name.as_deref(), Some("ROTH IRA"));
    assert!(prev.new_count >= 2);

    let to_apply: Vec<mimirwell_core::models::PositionsReconcileApplyItem> = prev
        .items
        .iter()
        .filter(|i| i.status != "missing_on_statement")
        .map(|i| mimirwell_core::models::PositionsReconcileApplyItem {
            ticker: i.ticker.clone(),
            asset_class: i.asset_class.clone(),
            sector: i.sector.clone(),
            is_money_market: i.is_money_market,
            shares: i.stmt_shares,
            cost_basis: i.stmt_cost_basis,
            price: i.stmt_price,
            target_subaccount_id: i.resolved_account_id.clone(),
            create_subaccount_name: if i.needs_new_subaccount { Some(i.suggested_subaccount_name.clone()) } else { None },
        })
        .collect();
    let res = mimirwell_core::io_ofx_csv::apply_positions_reconcile(
        &db,
        "primary_401k",
        &prev.statement_date,
        prev.statement_total_value,
        to_apply,
        vec![],
    )
    .unwrap();
    let _ = std::fs::remove_file(&pos_path);
    assert!(res.upserted_count >= 2);
    assert!(!db.list_reconciliation_sessions(Some("primary_401k")).unwrap().is_empty());

    // 2. Equity Grants, HSA Receipts, Charitable Gifts, Credit Card ROI & Sweep Rules
    let gid = db
        .upsert_equity_grant(&mimirwell_core::models::EquityGrant {
            id: String::new(),
            account_id: String::new(),
            company: "Sample Corp".into(),
            ticker: "SMPL".into(),
            grant_type: "RSU".into(),
            grant_date: "2025-01-15".into(),
            total_shares: Decimal::from(400),
            vested_shares: Decimal::from(100),
            strike_price: Decimal::ZERO,
            current_fmv: Decimal::from(150),
            vest_cadence_months: 3,
            next_vest_date: "2027-01-15".into(),
            shares_per_vest: Decimal::from(25),
            supplemental_withholding_pct: 22.0,
            marginal_tax_pct: 35.0,
            notes: String::new(),
        })
        .unwrap();
    assert_eq!(db.list_equity_grants().unwrap().len(), 1);
    db.delete_equity_grant(&gid).unwrap();

    let rid = db
        .upsert_hsa_receipt(&mimirwell_core::models::HsaReceipt {
            id: String::new(),
            service_date: "2026-06-10".into(),
            provider: "Sample Dental".into(),
            category: "Dental".into(),
            amount: Decimal::from(450),
            reimbursed: false,
            reimbursed_date: String::new(),
            receipt_ref: "receipt_01.pdf".into(),
            notes: String::new(),
            created_at: String::new(),
        })
        .unwrap();
    assert_eq!(db.list_hsa_receipts().unwrap().len(), 1);
    db.delete_hsa_receipt(&rid).unwrap();

    let cid = db
        .upsert_charitable_gift(&mimirwell_core::models::CharitableGift {
            id: String::new(),
            gift_date: "2026-11-20".into(),
            recipient: "Sample DAF".into(),
            vehicle: "Appreciated Stock".into(),
            ticker: "VTI".into(),
            shares: Decimal::from(20),
            fair_market_value: Decimal::from(5600),
            cost_basis: Decimal::from(2000),
            tax_year: 2026,
            notes: String::new(),
        })
        .unwrap();
    assert_eq!(db.list_charitable_gifts().unwrap().len(), 1);
    db.delete_charitable_gift(&cid).unwrap();

    db.upsert_credit_card_profile(&mimirwell_core::models::CreditCardProfile {
        id: String::new(),
        account_id: String::new(),
        card_name: "Sample Travel Card".into(),
        issuer: "Sample Bank".into(),
        annual_fee: Decimal::from(95),
        statement_credits_used: Decimal::from(50),
        base_rate_pct: 1.5,
        dining_rate_pct: 3.0,
        travel_rate_pct: 3.0,
        grocery_rate_pct: 3.0,
        point_value_cents: 1.25,
        notes: String::new(),
    })
    .unwrap();
    assert_eq!(db.evaluate_credit_card_roi().unwrap().len(), 1);

    let fi_base = db.get_fi_live_baseline().unwrap();
    assert!(fi_base.liquid_investable_net_worth >= Decimal::ZERO);
}
