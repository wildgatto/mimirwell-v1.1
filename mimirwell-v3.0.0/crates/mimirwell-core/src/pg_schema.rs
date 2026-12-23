use crate::db_conn::{DbConn, DbParam};
use crate::error::Result;

pub const PG_SCHEMA_VERSION: i64 = 2;

/// Meta table equivalent to SQLite `PRAGMA user_version` for PostgreSQL.
pub const PG_SCHEMA_META_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS mimirwell_schema_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP
);
"#;

/// Canonical PostgreSQL DDL covering all core, business, entity, and property tables.
pub const PG_CORE_SCHEMA_DDL: &str = r#"


            CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS ai_settings (
                id BIGINT PRIMARY KEY CHECK (id = 1),
                enabled BIGINT NOT NULL DEFAULT 0,
                provider TEXT NOT NULL DEFAULT 'ollama',
                base_url TEXT NOT NULL DEFAULT 'http://localhost:11434',
                model TEXT NOT NULL DEFAULT 'qwen3:8b',
                api_key TEXT NOT NULL DEFAULT '',
                timeout_secs BIGINT NOT NULL DEFAULT 45,
                allow_auto_create_accounts BIGINT NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT (TIMESTAMPTZ('now'))
            );
            CREATE TABLE IF NOT EXISTS dashboards (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                is_default BIGINT NOT NULL DEFAULT 0,
                sort_order BIGINT NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (TIMESTAMPTZ('now'))
            );
            CREATE TABLE IF NOT EXISTS dashboard_widgets (
                id TEXT PRIMARY KEY,
                dashboard_id TEXT NOT NULL REFERENCES dashboards(id) ON DELETE CASCADE,
                widget_type TEXT NOT NULL,
                title TEXT NOT NULL,
                col_span BIGINT NOT NULL DEFAULT 1,
                sort_order BIGINT NOT NULL DEFAULT 0,
                config_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE INDEX IF NOT EXISTS idx_dashboard_widgets_dash
                ON dashboard_widgets(dashboard_id, sort_order);

            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                parent_id TEXT REFERENCES accounts(id) ON DELETE RESTRICT,
                name TEXT NOT NULL,
                account_type TEXT NOT NULL,
                tax_bucket TEXT NOT NULL DEFAULT 'Taxable',
                currency TEXT NOT NULL DEFAULT 'USD',
                owner TEXT NOT NULL DEFAULT 'Joint',
                is_liquid BIGINT NOT NULL DEFAULT 1,
                asset_category TEXT NOT NULL DEFAULT 'Cash',
                linked_asset_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                hidden BIGINT NOT NULL DEFAULT 0,
                closed BIGINT NOT NULL DEFAULT 0,
                beneficiary TEXT NOT NULL DEFAULT '',
                entity_id TEXT
            );

            CREATE TABLE IF NOT EXISTS fx_rates (
                currency TEXT PRIMARY KEY,
                usd_rate DOUBLE PRECISION NOT NULL
            );
            CREATE TABLE IF NOT EXISTS fx_rate_history (
                currency TEXT NOT NULL,
                as_of_date TEXT NOT NULL,
                usd_rate DOUBLE PRECISION NOT NULL,
                PRIMARY KEY (currency, as_of_date)
            );

            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY,
                date TEXT NOT NULL,
                description TEXT NOT NULL,
                fitid TEXT UNIQUE,
                needs_review BIGINT NOT NULL DEFAULT 0,
                entity_id TEXT
            );

            CREATE TABLE IF NOT EXISTS splits (
                id TEXT PRIMARY KEY,
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
                amount TEXT NOT NULL,
                memo TEXT NOT NULL DEFAULT '',
                reconcile_state TEXT NOT NULL DEFAULT 'N',
                currency TEXT NOT NULL DEFAULT 'USD',
                base_amount TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_splits_account ON splits(account_id);
            CREATE INDEX IF NOT EXISTS idx_splits_tx ON splits(transaction_id);

            CREATE TABLE IF NOT EXISTS holdings (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                ticker TEXT NOT NULL,
                asset_class TEXT NOT NULL DEFAULT 'US Equity',
                sector TEXT NOT NULL DEFAULT 'Broad Market',
                shares TEXT NOT NULL,
                cost_basis TEXT NOT NULL,
                current_price TEXT NOT NULL,
                expense_ratio_pct DOUBLE PRECISION NOT NULL DEFAULT 0.05,
                dividend_yield_pct DOUBLE PRECISION NOT NULL DEFAULT 1.50,
                entity_id TEXT
            );

            CREATE TABLE IF NOT EXISTS tax_lots (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                ticker TEXT NOT NULL,
                acquired_date TEXT NOT NULL,
                shares TEXT NOT NULL,
                remaining_shares TEXT NOT NULL,
                cost_basis_per_share TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS lot_disposals (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                ticker TEXT NOT NULL,
                disposed_date TEXT NOT NULL,
                shares TEXT NOT NULL,
                proceeds TEXT NOT NULL,
                cost_basis TEXT NOT NULL,
                realized_gain TEXT NOT NULL,
                is_long_term BIGINT NOT NULL,
                acquired_date TEXT NOT NULL DEFAULT '',
                lot_id TEXT,
                wash_sale_disallowed TEXT NOT NULL DEFAULT '0',
                form_8949_box TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS allocation_targets (
                asset_class TEXT PRIMARY KEY,
                target_pct DOUBLE PRECISION NOT NULL
            );

            CREATE TABLE IF NOT EXISTS market_snapshots (
                ticker TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                sector TEXT NOT NULL,
                price TEXT NOT NULL,
                pe_ratio DOUBLE PRECISION NOT NULL,
                forward_pe DOUBLE PRECISION NOT NULL,
                fcf_yield_pct DOUBLE PRECISION NOT NULL,
                dividend_yield_pct DOUBLE PRECISION NOT NULL,
                payout_ratio_pct DOUBLE PRECISION NOT NULL,
                rsi_14 DOUBLE PRECISION NOT NULL,
                momentum_6m_pct DOUBLE PRECISION NOT NULL,
                sma_200_ratio DOUBLE PRECISION NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS screener_results (
                id TEXT PRIMARY KEY,
                run_date TEXT NOT NULL,
                ticker TEXT NOT NULL,
                name TEXT NOT NULL,
                sector TEXT NOT NULL,
                price TEXT NOT NULL,
                total_score DOUBLE PRECISION NOT NULL,
                value_score DOUBLE PRECISION NOT NULL,
                quality_score DOUBLE PRECISION NOT NULL,
                momentum_score DOUBLE PRECISION NOT NULL,
                income_score DOUBLE PRECISION NOT NULL,
                signal TEXT NOT NULL,
                rationale TEXT NOT NULL,
                ai_thesis_json TEXT
            );

            CREATE TABLE IF NOT EXISTS watchlist (
                id TEXT PRIMARY KEY,
                ticker TEXT NOT NULL UNIQUE,
                target_buy_price TEXT NOT NULL,
                notes TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS goals (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                category TEXT NOT NULL,
                target_amount TEXT NOT NULL,
                current_amount TEXT NOT NULL,
                target_date TEXT NOT NULL,
                priority BIGINT NOT NULL DEFAULT 1,
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS transaction_tags (
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                tag TEXT NOT NULL,
                PRIMARY KEY (transaction_id, tag)
            );
            CREATE INDEX IF NOT EXISTS idx_tx_tags_tag ON transaction_tags(tag);

            CREATE TABLE IF NOT EXISTS spending_watchlists (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                tag_filter TEXT NOT NULL DEFAULT '',
                account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                payee_pattern TEXT NOT NULL DEFAULT '',
                monthly_cap TEXT NOT NULL DEFAULT '0',
                pinned BIGINT NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS debt_items (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                balance TEXT NOT NULL,
                apr_pct DOUBLE PRECISION NOT NULL,
                min_payment TEXT NOT NULL,
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS budgets (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                monthly_limit TEXT NOT NULL,
                rollover BIGINT NOT NULL DEFAULT 0,
                period TEXT NOT NULL DEFAULT 'Monthly'
            );

            CREATE TABLE IF NOT EXISTS smart_rules (
                id TEXT PRIMARY KEY,
                pattern TEXT NOT NULL,
                normalized_payee TEXT NOT NULL DEFAULT '',
                target_account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                priority BIGINT NOT NULL DEFAULT 100,
                is_regex BIGINT NOT NULL DEFAULT 0,
                min_amount TEXT,
                max_amount TEXT,
                split_template_json TEXT
            );

            CREATE TABLE IF NOT EXISTS recurring_bills (
                id TEXT PRIMARY KEY,
                description TEXT NOT NULL,
                amount TEXT NOT NULL,
                cadence_days BIGINT NOT NULL DEFAULT 30,
                next_due_date TEXT NOT NULL,
                category TEXT NOT NULL,
                is_income BIGINT NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS net_worth_snapshots (
                date TEXT PRIMARY KEY,
                total_assets TEXT NOT NULL,
                total_liabilities TEXT NOT NULL,
                net_worth TEXT NOT NULL,
                liquid_net_worth TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS estate_documents (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                category TEXT NOT NULL,
                location TEXT NOT NULL,
                notes TEXT NOT NULL,
                verified BIGINT NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS simplefin_mappings (
                external_id TEXT PRIMARY KEY,
                external_name TEXT NOT NULL,
                external_org TEXT NOT NULL DEFAULT '',
                local_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS custom_categories (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                kind TEXT NOT NULL DEFAULT 'Asset'
            );

            CREATE TABLE IF NOT EXISTS receipt_attachments (
                id TEXT PRIMARY KEY,
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                file_name TEXT NOT NULL,
                stored_path TEXT NOT NULL,
                mime_type TEXT NOT NULL,
                merchant TEXT NOT NULL DEFAULT '',
                extracted_total TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS insurance_policies (
                id TEXT PRIMARY KEY,
                policy_type TEXT NOT NULL,
                provider TEXT NOT NULL,
                policy_number TEXT NOT NULL DEFAULT '',
                insured_person TEXT NOT NULL DEFAULT 'Joint',
                coverage_amount TEXT NOT NULL,
                deductible TEXT NOT NULL DEFAULT '0',
                annual_premium TEXT NOT NULL DEFAULT '0',
                renewal_date TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                property_id TEXT
            );

            CREATE TABLE IF NOT EXISTS alert_rules (
                id TEXT PRIMARY KEY,
                rule_type TEXT NOT NULL,
                threshold TEXT NOT NULL,
                enabled BIGINT NOT NULL DEFAULT 1,
                label TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tickers (
                symbol TEXT PRIMARY KEY,
                name TEXT NOT NULL DEFAULT '',
                exchange TEXT NOT NULL DEFAULT '',
                asset_class TEXT NOT NULL DEFAULT 'US Equity',
                sector TEXT NOT NULL DEFAULT 'Broad Market',
                currency TEXT NOT NULL DEFAULT 'USD',
                last_price TEXT NOT NULL DEFAULT '0',
                prev_close TEXT NOT NULL DEFAULT '0',
                price_source TEXT NOT NULL DEFAULT 'manual',
                manual_override BIGINT NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL DEFAULT ''
            );

            CREATE TABLE IF NOT EXISTS ticker_price_history (
                id BIGSERIAL PRIMARY KEY,
                symbol TEXT NOT NULL,
                as_of_date TEXT NOT NULL,
                price TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'manual',
                UNIQUE(symbol, as_of_date)
            );
            CREATE INDEX IF NOT EXISTS idx_ticker_history_symbol ON ticker_price_history(symbol, as_of_date DESC);

            CREATE TABLE IF NOT EXISTS quote_settings (
                id BIGINT PRIMARY KEY CHECK (id = 1),
                providers_json TEXT NOT NULL,
                finnhub_api_key TEXT NOT NULL DEFAULT '',
                alpha_vantage_api_key TEXT NOT NULL DEFAULT '',
                twelve_data_api_key TEXT NOT NULL DEFAULT '',
                enable_scraping BIGINT NOT NULL DEFAULT 1,
                timeout_secs BIGINT NOT NULL DEFAULT 12,
                updated_at TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS subscription_trackers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                amount TEXT NOT NULL,
                cadence_days BIGINT NOT NULL DEFAULT 30,
                next_renewal_date TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'Active',
                cancel_url TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                last_price TEXT
            );
            CREATE TABLE IF NOT EXISTS sinking_funds (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                target_amount TEXT NOT NULL,
                current_saved TEXT NOT NULL DEFAULT '0',
                target_date TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'General',
                linked_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL
            );
            CREATE TABLE IF NOT EXISTS reconciliation_sessions (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
                statement_date TEXT NOT NULL,
                ending_balance TEXT NOT NULL,
                cleared_count BIGINT NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS property_assets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                property_type TEXT NOT NULL DEFAULT 'RealEstate',
                identifier TEXT NOT NULL DEFAULT '',
                purchase_date TEXT NOT NULL DEFAULT '',
                purchase_price TEXT NOT NULL DEFAULT '0',
                current_value TEXT NOT NULL DEFAULT '0',
                loan_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                asset_account_id TEXT REFERENCES accounts(id) ON DELETE SET NULL,
                annual_appreciation_pct TEXT NOT NULL DEFAULT '0',
                annual_tax_cost TEXT NOT NULL DEFAULT '0',
                annual_insurance_cost TEXT NOT NULL DEFAULT '0',
                annual_maintenance_budget TEXT NOT NULL DEFAULT '0',
                metric_value BIGINT,
                year_built_or_model BIGINT,
                auto_price_enabled BIGINT NOT NULL DEFAULT 1,
                pricing_provider TEXT NOT NULL DEFAULT 'model',
                last_valued_at TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                sub_type TEXT NOT NULL DEFAULT '',
                land_value TEXT NOT NULL DEFAULT '0',
                placed_in_service_date TEXT NOT NULL DEFAULT '',
                recovery_period_yrs TEXT NOT NULL DEFAULT '27.5',
                mileage_or_hours_unit TEXT NOT NULL DEFAULT '',
                condition_grade TEXT NOT NULL DEFAULT '',
                location_room TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS property_valuations (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                valuation_date TEXT NOT NULL,
                value TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'Manual',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS property_maintenance (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                service_date TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Maintenance',
                description TEXT NOT NULL,
                cost TEXT NOT NULL DEFAULT '0',
                vendor TEXT NOT NULL DEFAULT '',
                is_capital_improvement BIGINT NOT NULL DEFAULT 0,
                transaction_id TEXT,
                receipt_id TEXT,
                odometer_or_hours BIGINT
            );

            CREATE TABLE IF NOT EXISTS biz_customers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                company TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                address TEXT NOT NULL DEFAULT '',
                tax_id TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Active',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_leads (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                company TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT '',
                source TEXT NOT NULL DEFAULT 'Referral',
                stage TEXT NOT NULL DEFAULT 'New',
                estimated_value TEXT NOT NULL DEFAULT '0',
                probability_pct BIGINT NOT NULL DEFAULT 25,
                expected_close_date TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                converted_customer_id TEXT REFERENCES biz_customers(id) ON DELETE SET NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_quotes (
                id TEXT PRIMARY KEY,
                quote_number TEXT NOT NULL UNIQUE,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                title TEXT NOT NULL DEFAULT '',
                issue_date TEXT NOT NULL,
                valid_until TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Draft',
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_quote_items (
                id TEXT PRIMARY KEY,
                quote_id TEXT NOT NULL REFERENCES biz_quotes(id) ON DELETE CASCADE,
                description TEXT NOT NULL,
                quantity TEXT NOT NULL DEFAULT '1',
                unit_price TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS biz_invoices (
                id TEXT PRIMARY KEY,
                invoice_number TEXT NOT NULL UNIQUE,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                quote_id TEXT REFERENCES biz_quotes(id) ON DELETE SET NULL,
                issue_date TEXT NOT NULL,
                due_date TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'Draft',
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                amount_paid TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_invoice_items (
                id TEXT PRIMARY KEY,
                invoice_id TEXT NOT NULL REFERENCES biz_invoices(id) ON DELETE CASCADE,
                description TEXT NOT NULL,
                quantity TEXT NOT NULL DEFAULT '1',
                unit_price TEXT NOT NULL DEFAULT '0'
            );
            CREATE TABLE IF NOT EXISTS property_market_cache (
                cache_key TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                region_or_segment TEXT NOT NULL,
                index_value TEXT NOT NULL DEFAULT '0',
                yoy_change_pct TEXT NOT NULL DEFAULT '0',
                as_of_date TEXT NOT NULL,
                fetched_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS biz_recurring_invoices (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL REFERENCES biz_customers(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                cadence_days BIGINT NOT NULL DEFAULT 30,
                next_issue_date TEXT NOT NULL,
                tax_rate_pct TEXT NOT NULL DEFAULT '0',
                discount_amount TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT '',
                items_json TEXT NOT NULL DEFAULT '[]',
                active BIGINT NOT NULL DEFAULT 1,
                last_generated_date TEXT
            );
            CREATE TABLE IF NOT EXISTS dismissed_alerts (
                alert_key TEXT PRIMARY KEY,
                dismissed_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS property_rental_entries (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                entry_date TEXT NOT NULL,
                kind TEXT NOT NULL,
                schedule_e_line TEXT NOT NULL,
                amount TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL,
                transaction_id TEXT,
                unit_id TEXT,
                receipt_id TEXT
            );
            CREATE TABLE IF NOT EXISTS biz_invoice_payments (
                id TEXT PRIMARY KEY,
                invoice_id TEXT NOT NULL REFERENCES biz_invoices(id) ON DELETE CASCADE,
                payment_date TEXT NOT NULL,
                amount TEXT NOT NULL,
                method TEXT NOT NULL DEFAULT 'ACH',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS beneficiary_designations (
                account_id TEXT PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
                primary_beneficiary TEXT NOT NULL DEFAULT '',
                primary_pct DOUBLE PRECISION NOT NULL DEFAULT 100.0,
                contingent_beneficiary TEXT NOT NULL DEFAULT '',
                contingent_pct DOUBLE PRECISION NOT NULL DEFAULT 100.0,
                per_stirpes BIGINT NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS paycheck_allocations (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                match_pattern TEXT NOT NULL DEFAULT '',
                target_kind TEXT NOT NULL,
                target_id TEXT NOT NULL,
                target_label TEXT NOT NULL DEFAULT '',
                pct_or_fixed TEXT NOT NULL DEFAULT 'pct',
                amount_or_pct TEXT NOT NULL DEFAULT '0',
                active BIGINT NOT NULL DEFAULT 1
            );
            CREATE TABLE IF NOT EXISTS ledger_audit_log (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                action TEXT NOT NULL,
                entity_type TEXT NOT NULL,
                entity_id TEXT NOT NULL,
                summary TEXT NOT NULL,
                details_json TEXT NOT NULL DEFAULT '{}'
            );
            CREATE TABLE IF NOT EXISTS equity_grants (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL DEFAULT '',
                company TEXT NOT NULL,
                ticker TEXT NOT NULL,
                grant_type TEXT NOT NULL DEFAULT 'RSU',
                grant_date TEXT NOT NULL,
                total_shares TEXT NOT NULL DEFAULT '0',
                vested_shares TEXT NOT NULL DEFAULT '0',
                strike_price TEXT NOT NULL DEFAULT '0',
                current_fmv TEXT NOT NULL DEFAULT '0',
                vest_cadence_months BIGINT NOT NULL DEFAULT 3,
                next_vest_date TEXT NOT NULL DEFAULT '',
                shares_per_vest TEXT NOT NULL DEFAULT '0',
                supplemental_withholding_pct DOUBLE PRECISION NOT NULL DEFAULT 22.0,
                marginal_tax_pct DOUBLE PRECISION NOT NULL DEFAULT 35.0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS hsa_receipts (
                id TEXT PRIMARY KEY,
                service_date TEXT NOT NULL,
                provider TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Medical',
                amount TEXT NOT NULL DEFAULT '0',
                reimbursed BIGINT NOT NULL DEFAULT 0,
                reimbursed_date TEXT NOT NULL DEFAULT '',
                receipt_ref TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS charitable_gifts (
                id TEXT PRIMARY KEY,
                gift_date TEXT NOT NULL,
                recipient TEXT NOT NULL,
                vehicle TEXT NOT NULL DEFAULT 'Cash',
                ticker TEXT NOT NULL DEFAULT '',
                shares TEXT NOT NULL DEFAULT '0',
                fair_market_value TEXT NOT NULL DEFAULT '0',
                cost_basis TEXT NOT NULL DEFAULT '0',
                tax_year BIGINT NOT NULL,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS credit_card_profiles (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL DEFAULT '',
                card_name TEXT NOT NULL,
                issuer TEXT NOT NULL DEFAULT '',
                annual_fee TEXT NOT NULL DEFAULT '0',
                statement_credits_used TEXT NOT NULL DEFAULT '0',
                base_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 1.5,
                dining_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 3.0,
                travel_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 3.0,
                grocery_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 3.0,
                point_value_cents DOUBLE PRECISION NOT NULL DEFAULT 1.0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS sweep_rules (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                source_account_id TEXT NOT NULL,
                target_account_id TEXT NOT NULL,
                threshold_balance TEXT NOT NULL DEFAULT '5000',
                sweep_pct DOUBLE PRECISION NOT NULL DEFAULT 100.0,
                min_sweep_amount TEXT NOT NULL DEFAULT '50',
                active BIGINT NOT NULL DEFAULT 1,
                last_run_at TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS entities (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                entity_type TEXT NOT NULL DEFAULT 'personal',
                ein_masked TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS trust_models (
                id TEXT PRIMARY KEY,
                trust_name TEXT NOT NULL,
                trust_type TEXT NOT NULL DEFAULT 'revocable',
                initial_principal TEXT NOT NULL DEFAULT '0',
                annual_distribution_pct DOUBLE PRECISION NOT NULL DEFAULT 4.0,
                grantor TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS qsbs_lots (
                id TEXT PRIMARY KEY,
                issuer TEXT NOT NULL,
                acquired_date TEXT NOT NULL,
                cost_basis TEXT NOT NULL DEFAULT '0',
                shares TEXT NOT NULL DEFAULT '0',
                is_c_corp BIGINT NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_vendors (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                email TEXT NOT NULL DEFAULT '',
                tin_masked TEXT NOT NULL DEFAULT '',
                w9_on_file BIGINT NOT NULL DEFAULT 0,
                is_1099_eligible BIGINT NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_bills (
                id TEXT PRIMARY KEY,
                vendor_id TEXT NOT NULL,
                bill_number TEXT NOT NULL DEFAULT '',
                issue_date TEXT NOT NULL,
                due_date TEXT NOT NULL,
                amount TEXT NOT NULL DEFAULT '0',
                paid_amount TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'unpaid',
                category TEXT NOT NULL DEFAULT 'Contractor'
            );
            CREATE TABLE IF NOT EXISTS biz_bill_payments (
                id TEXT PRIMARY KEY,
                bill_id TEXT NOT NULL,
                payment_date TEXT NOT NULL,
                amount TEXT NOT NULL DEFAULT '0',
                method TEXT NOT NULL DEFAULT 'ACH'
            );
            CREATE TABLE IF NOT EXISTS biz_projects (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                name TEXT NOT NULL,
                billing_type TEXT NOT NULL DEFAULT 'hourly',
                hourly_rate TEXT NOT NULL DEFAULT '0',
                retainer_budget TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'active'
            );
            CREATE TABLE IF NOT EXISTS biz_time_entries (
                id TEXT PRIMARY KEY,
                project_id TEXT NOT NULL,
                entry_date TEXT NOT NULL,
                hours DOUBLE PRECISION NOT NULL DEFAULT 0.0,
                billable BIGINT NOT NULL DEFAULT 1,
                invoiced BIGINT NOT NULL DEFAULT 0,
                description TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_mileage_logs (
                id TEXT PRIMARY KEY,
                trip_date TEXT NOT NULL,
                purpose TEXT NOT NULL,
                miles DOUBLE PRECISION NOT NULL DEFAULT 0.0,
                rate_per_mile TEXT NOT NULL DEFAULT '0.70'
            );
            CREATE TABLE IF NOT EXISTS biz_contacts (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                name TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT '',
                email TEXT NOT NULL DEFAULT '',
                phone TEXT NOT NULL DEFAULT ''
            );
            CREATE TABLE IF NOT EXISTS biz_interactions (
                id TEXT PRIMARY KEY,
                customer_id TEXT NOT NULL,
                contact_id TEXT NOT NULL DEFAULT '',
                channel TEXT NOT NULL DEFAULT 'email',
                summary TEXT NOT NULL,
                follow_up_date TEXT NOT NULL DEFAULT '',
                completed BIGINT NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS biz_catalog_items (
                id TEXT PRIMARY KEY,
                sku TEXT NOT NULL,
                name TEXT NOT NULL,
                unit_price TEXT NOT NULL DEFAULT '0',
                cogs TEXT NOT NULL DEFAULT '0',
                taxable BIGINT NOT NULL DEFAULT 1,
                stock_qty DOUBLE PRECISION NOT NULL DEFAULT 0.0
            );
INSERT INTO fx_rates (currency, usd_rate)
VALUES ('USD', 1.0), ('EUR', 1.08), ('GBP', 1.27), ('CAD', 0.72), ('JPY', 0.0066)
ON CONFLICT (currency) DO NOTHING;

CREATE TABLE IF NOT EXISTS holding_tx_sync (
    transaction_id TEXT PRIMARY KEY,
    synced_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS property_maint_tasks (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Maintenance',
                interval_days BIGINT,
                interval_miles_or_hours BIGINT,
                last_done_date TEXT,
                last_done_metric BIGINT,
                next_due_date TEXT,
                next_due_metric BIGINT,
                estimated_cost TEXT NOT NULL DEFAULT '0',
                priority TEXT NOT NULL DEFAULT 'Normal',
                active BIGINT NOT NULL DEFAULT 1,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_maint_tasks_prop ON property_maint_tasks(property_id, next_due_date);

            CREATE TABLE IF NOT EXISTS property_systems (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                system_name TEXT NOT NULL,
                manufacturer TEXT NOT NULL DEFAULT '',
                model_number TEXT NOT NULL DEFAULT '',
                serial_number TEXT NOT NULL DEFAULT '',
                installed_date TEXT NOT NULL DEFAULT '',
                expected_lifespan_yrs BIGINT NOT NULL DEFAULT 15,
                replacement_cost TEXT NOT NULL DEFAULT '0',
                warranty_expires TEXT,
                warranty_provider TEXT NOT NULL DEFAULT '',
                manual_url_or_path TEXT NOT NULL DEFAULT '',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_systems_prop ON property_systems(property_id);

            CREATE TABLE IF NOT EXISTS property_units (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                unit_label TEXT NOT NULL,
                beds TEXT NOT NULL DEFAULT '0',
                baths TEXT NOT NULL DEFAULT '0',
                sq_ft BIGINT NOT NULL DEFAULT 0,
                market_rent TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'Vacant'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_units_prop ON property_units(property_id);

            CREATE TABLE IF NOT EXISTS property_leases (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                unit_id TEXT REFERENCES property_units(id) ON DELETE SET NULL,
                tenant_name TEXT NOT NULL,
                tenant_contact TEXT NOT NULL DEFAULT '',
                start_date TEXT NOT NULL,
                end_date TEXT NOT NULL,
                monthly_rent TEXT NOT NULL DEFAULT '0',
                security_deposit TEXT NOT NULL DEFAULT '0',
                deposit_liability_account_id TEXT,
                late_fee_grace_days BIGINT NOT NULL DEFAULT 5,
                late_fee_amount TEXT NOT NULL DEFAULT '0',
                status TEXT NOT NULL DEFAULT 'Active',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_leases_prop ON property_leases(property_id, status);

            CREATE TABLE IF NOT EXISTS property_loans (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                loan_account_id TEXT,
                lender TEXT NOT NULL DEFAULT '',
                lien_position BIGINT NOT NULL DEFAULT 1,
                original_principal TEXT NOT NULL DEFAULT '0',
                interest_rate_pct TEXT NOT NULL DEFAULT '0',
                term_months BIGINT NOT NULL DEFAULT 360,
                start_date TEXT NOT NULL DEFAULT '',
                monthly_pi TEXT NOT NULL DEFAULT '0',
                monthly_escrow_tax TEXT NOT NULL DEFAULT '0',
                monthly_escrow_ins TEXT NOT NULL DEFAULT '0',
                monthly_pmi TEXT NOT NULL DEFAULT '0',
                pmi_dropoff_ltv_pct TEXT NOT NULL DEFAULT '78.0',
                escrow_balance TEXT NOT NULL DEFAULT '0'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_loans_prop ON property_loans(property_id, lien_position);

            CREATE TABLE IF NOT EXISTS vehicle_fuel_logs (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                fill_date TEXT NOT NULL,
                odometer BIGINT NOT NULL DEFAULT 0,
                quantity TEXT NOT NULL DEFAULT '0',
                unit TEXT NOT NULL DEFAULT 'gal',
                unit_price TEXT NOT NULL DEFAULT '0',
                total_cost TEXT NOT NULL DEFAULT '0',
                is_full_tank BIGINT NOT NULL DEFAULT 1,
                station TEXT NOT NULL DEFAULT '',
                transaction_id TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_veh_fuel_prop ON vehicle_fuel_logs(property_id, fill_date DESC);

            CREATE TABLE IF NOT EXISTS home_inventory_items (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                room TEXT NOT NULL DEFAULT '',
                item_name TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'General',
                brand_model TEXT NOT NULL DEFAULT '',
                serial_number TEXT NOT NULL DEFAULT '',
                purchase_date TEXT NOT NULL DEFAULT '',
                purchase_price TEXT NOT NULL DEFAULT '0',
                replacement_cost TEXT NOT NULL DEFAULT '0',
                receipt_id TEXT,
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_home_inv_prop ON home_inventory_items(property_id, room);


CREATE TABLE IF NOT EXISTS property_depreciation_schedules (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                asset_component TEXT NOT NULL,
                placed_in_service_date TEXT NOT NULL,
                depreciable_basis TEXT NOT NULL DEFAULT '0',
                recovery_period_yrs TEXT NOT NULL DEFAULT '27.5',
                method TEXT NOT NULL DEFAULT 'GDS_SL',
                convention TEXT NOT NULL DEFAULT 'MM',
                bonus_depreciation_pct TEXT NOT NULL DEFAULT '0',
                accumulated_prior_depr TEXT NOT NULL DEFAULT '0'
            );
            CREATE INDEX IF NOT EXISTS idx_prop_depr_prop ON property_depreciation_schedules(property_id);

            CREATE TABLE IF NOT EXISTS property_tax_assessments (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                tax_year BIGINT NOT NULL,
                assessed_value TEXT NOT NULL DEFAULT '0',
                market_value_est TEXT NOT NULL DEFAULT '0',
                homestead_exemption TEXT NOT NULL DEFAULT '0',
                millage_rate TEXT NOT NULL DEFAULT '0',
                annual_tax_bill TEXT NOT NULL DEFAULT '0',
                appeal_status TEXT NOT NULL DEFAULT 'None',
                appeal_deadline TEXT,
                appeal_notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_prop_tax_assess_prop ON property_tax_assessments(property_id, tax_year DESC);

            CREATE TABLE IF NOT EXISTS collectible_items (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Collectible',
                grading_authority TEXT NOT NULL DEFAULT '',
                grade_or_cert_no TEXT NOT NULL DEFAULT '',
                acquisition_date TEXT NOT NULL DEFAULT '',
                cost_basis TEXT NOT NULL DEFAULT '0',
                estimated_value TEXT NOT NULL DEFAULT '0',
                insurance_rider_amount TEXT NOT NULL DEFAULT '0',
                provenance_notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_collectibles_prop ON collectible_items(property_id);

            CREATE TABLE IF NOT EXISTS equipment_usage_logs (
                id TEXT PRIMARY KEY,
                property_id TEXT NOT NULL REFERENCES property_assets(id) ON DELETE CASCADE,
                log_date TEXT NOT NULL,
                hours_reading TEXT NOT NULL DEFAULT '0',
                business_use_pct TEXT NOT NULL DEFAULT '0',
                notes TEXT NOT NULL DEFAULT ''
            );
            CREATE INDEX IF NOT EXISTS idx_equip_usage_prop ON equipment_usage_logs(property_id, log_date DESC);

            -- Core query-path indexes mirrored from SQLite db.rs
            CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(date DESC);
            CREATE INDEX IF NOT EXISTS idx_transactions_date_id ON transactions(date DESC, id DESC);
            CREATE INDEX IF NOT EXISTS idx_transactions_needs_review ON transactions(needs_review);
            CREATE INDEX IF NOT EXISTS idx_accounts_parent ON accounts(parent_id);
            CREATE INDEX IF NOT EXISTS idx_accounts_type ON accounts(account_type);
            CREATE INDEX IF NOT EXISTS idx_holdings_account ON holdings(account_id);
            CREATE INDEX IF NOT EXISTS idx_tax_lots_acct_ticker ON tax_lots(account_id, ticker);
            CREATE INDEX IF NOT EXISTS idx_lot_disposals_acct_date ON lot_disposals(account_id, disposed_date);
            CREATE INDEX IF NOT EXISTS idx_receipts_tx ON receipt_attachments(transaction_id);
            CREATE INDEX IF NOT EXISTS idx_fx_hist ON fx_rate_history(currency, as_of_date DESC);
            CREATE INDEX IF NOT EXISTS idx_prop_val_prop ON property_valuations(property_id, valuation_date DESC);
            CREATE INDEX IF NOT EXISTS idx_prop_maint_prop ON property_maintenance(property_id, service_date DESC);
            CREATE INDEX IF NOT EXISTS idx_biz_quote_items ON biz_quote_items(quote_id);
            CREATE INDEX IF NOT EXISTS idx_biz_invoice_items ON biz_invoice_items(invoice_id);
            CREATE INDEX IF NOT EXISTS idx_biz_rec_inv_next ON biz_recurring_invoices(next_issue_date);
            CREATE INDEX IF NOT EXISTS idx_prop_rental_prop ON property_rental_entries(property_id, entry_date DESC);
            CREATE INDEX IF NOT EXISTS idx_biz_inv_pay_inv ON biz_invoice_payments(invoice_id, payment_date DESC);
            CREATE INDEX IF NOT EXISTS idx_audit_created ON ledger_audit_log(created_at DESC);
            CREATE INDEX IF NOT EXISTS idx_audit_action ON ledger_audit_log(action);
            CREATE INDEX IF NOT EXISTS idx_equity_grants_ticker ON equity_grants(ticker);
            CREATE INDEX IF NOT EXISTS idx_hsa_receipts_date ON hsa_receipts(service_date DESC);
            CREATE INDEX IF NOT EXISTS idx_charitable_gifts_year ON charitable_gifts(tax_year DESC, gift_date DESC);

"#;

/// Bootstraps all PostgreSQL tables, indexes, and the `mimirwell_schema_meta` version record idempotently.
/// Fast-paths immediately with a single query when the schema is already at `PG_SCHEMA_VERSION`.
pub fn bootstrap_postgres_schema(conn: &mut DbConn) -> Result<()> {
    // Fast path: check schema_version with a single round-trip before running DDL.
    let current = conn
        .query_map(
            "SELECT value FROM mimirwell_schema_meta WHERE key = ?",
            &[DbParam::Text("schema_version".to_string())],
            |row| row.get_string(0),
        )
        .ok()
        .and_then(|mut rows| rows.pop())
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    if current == PG_SCHEMA_VERSION {
        return Ok(());
    }

    conn.execute_batch(PG_SCHEMA_META_DDL)?;
    conn.execute_batch(PG_CORE_SCHEMA_DDL)?;
    conn.execute_batch(
        "ALTER TABLE holding_tx_sync ADD COLUMN IF NOT EXISTS transaction_id TEXT;
         ALTER TABLE holding_tx_sync ADD COLUMN IF NOT EXISTS synced_at TEXT;",
    )?;
    let _ = conn.execute_batch("ANALYZE;");
    set_pg_schema_version(conn, PG_SCHEMA_VERSION)?;
    Ok(())
}

/// Reads the current PostgreSQL schema version from `mimirwell_schema_meta`.
pub fn get_pg_schema_version(conn: &mut DbConn) -> Result<i64> {
    conn.execute_batch(PG_SCHEMA_META_DDL)?;
    let rows = conn.query_map(
        "SELECT value FROM mimirwell_schema_meta WHERE key = ?",
        &[DbParam::Text("schema_version".to_string())],
        |row| row.get_string(0),
    )?;
    match rows.into_iter().next() {
        Some(v) => Ok(v.parse::<i64>().unwrap_or(0)),
        None => Ok(0),
    }
}

/// Writes the current PostgreSQL schema version into `mimirwell_schema_meta`.
pub fn set_pg_schema_version(conn: &mut DbConn, version: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO mimirwell_schema_meta (key, value, updated_at) VALUES (?, ?, CURRENT_TIMESTAMP) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = CURRENT_TIMESTAMP",
        &[
            DbParam::Text("schema_version".to_string()),
            DbParam::Text(version.to_string()),
        ],
    )?;
    Ok(())
}

/// Returns the canonical list of all MimirWell tables in topological FK-safe order.
pub const ALL_TABLES_FK_ORDER: &[&str] = &[
    "meta",
    "ai_settings",
    "dashboards",
    "dashboard_widgets",
    "accounts",
    "fx_rates",
    "fx_rate_history",
    "transactions",
    "splits",
    "holdings",
    "tax_lots",
    "lot_disposals",
    "allocation_targets",
    "market_snapshots",
    "screener_results",
    "watchlist",
    "goals",
    "transaction_tags",
    "spending_watchlists",
    "debt_items",
    "budgets",
    "smart_rules",
    "recurring_bills",
    "net_worth_snapshots",
    "estate_documents",
    "simplefin_mappings",
    "custom_categories",
    "receipt_attachments",
    "insurance_policies",
    "alert_rules",
    "app_settings",
    "tickers",
    "ticker_price_history",
    "quote_settings",
    "subscription_trackers",
    "sinking_funds",
    "reconciliation_sessions",
    "property_assets",
    "property_valuations",
    "property_maintenance",
    "biz_customers",
    "biz_leads",
    "biz_quotes",
    "biz_quote_items",
    "biz_invoices",
    "biz_invoice_items",
    "property_market_cache",
    "biz_recurring_invoices",
    "dismissed_alerts",
    "property_rental_entries",
    "biz_invoice_payments",
    "beneficiary_designations",
    "paycheck_allocations",
    "ledger_audit_log",
    "equity_grants",
    "hsa_receipts",
    "charitable_gifts",
    "credit_card_profiles",
    "sweep_rules",
    "entities",
    "trust_models",
    "qsbs_lots",
    "biz_vendors",
    "biz_bills",
    "biz_bill_payments",
    "biz_projects",
    "biz_time_entries",
    "biz_mileage_logs",
    "biz_contacts",
    "biz_interactions",
    "biz_catalog_items",
    "holding_tx_sync",
    "property_maint_tasks",
    "property_systems",
    "property_units",
    "property_leases",
    "property_loans",
    "vehicle_fuel_logs",
    "home_inventory_items",
    "property_depreciation_schedules",
    "property_tax_assessments",
    "collectible_items",
    "equipment_usage_logs",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pg_schema_contains_all_expected_tables() {
        assert!(PG_SCHEMA_META_DDL.contains("mimirwell_schema_meta"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS accounts"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS transactions"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS splits"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS holding_tx_sync"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS property_maint_tasks"));
        assert!(PG_CORE_SCHEMA_DDL.contains("CREATE TABLE IF NOT EXISTS property_depreciation_schedules"));
        assert!(!PG_CORE_SCHEMA_DDL.contains("AUTOINCREMENT"));
        assert!(!PG_CORE_SCHEMA_DDL.contains("PRAGMA"));
        assert!(ALL_TABLES_FK_ORDER.len() >= 70);
    }

    #[test]
    fn sqlite_schema_matches_pg_schema_tables_and_columns() {
        let db = crate::Database::open_in_memory().expect("open in-memory sqlite");
        let mut stmt = db
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .expect("query sqlite_master");
        let sqlite_tables: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .expect("map table names")
            .collect::<std::result::Result<Vec<_>, _>>()
            .expect("collect table names");

        // Parse CREATE TABLE blocks from PG_CORE_SCHEMA_DDL into table -> set of column names
        let mut pg_tables: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
            std::collections::BTreeMap::new();
        let mut current_table: Option<String> = None;
        for raw_line in PG_CORE_SCHEMA_DDL.lines() {
            let line = raw_line.trim();
            if let Some(rest) = line.strip_prefix("CREATE TABLE IF NOT EXISTS ") {
                let name = rest
                    .split(|c: char| c.is_whitespace() || c == '(')
                    .next()
                    .unwrap_or("")
                    .trim_matches('"')
                    .to_lowercase();
                if !name.is_empty() {
                    let entry = pg_tables.entry(name.clone()).or_default();
                    if let (Some(open), Some(close)) = (rest.find('('), rest.rfind(");")) {
                        for part in rest[open + 1..close].split(',') {
                            let col = part
                                .trim()
                                .split_whitespace()
                                .next()
                                .unwrap_or("")
                                .trim_matches('"')
                                .to_lowercase();
                            if !col.is_empty() {
                                entry.insert(col);
                            }
                        }
                        current_table = None;
                    } else {
                        current_table = Some(name);
                    }
                }
                continue;
            }
            if let Some(ref tbl) = current_table {
                if line.starts_with(");") {
                    current_table = None;
                    continue;
                }
                if line.is_empty() || line.starts_with("--") {
                    continue;
                }
                let upper = line.to_uppercase();
                if upper.starts_with("PRIMARY KEY")
                    || upper.starts_with("UNIQUE")
                    || upper.starts_with("FOREIGN KEY")
                    || upper.starts_with("CHECK")
                    || upper.starts_with("CONSTRAINT")
                {
                    continue;
                }
                let col = line
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches('"')
                    .trim_end_matches(',')
                    .to_lowercase();
                if !col.is_empty() {
                    pg_tables.entry(tbl.clone()).or_default().insert(col);
                }
            }
        }

        let fk_set: std::collections::BTreeSet<String> = ALL_TABLES_FK_ORDER
            .iter()
            .map(|t| t.to_lowercase())
            .collect();

        let mut missing_tables = Vec::new();
        let mut missing_from_fk_order = Vec::new();
        let mut missing_columns = Vec::new();
        let mut extra_pg_columns = Vec::new();

        for table in &sqlite_tables {
            let t_low = table.to_lowercase();
            let Some(pg_cols) = pg_tables.get(&t_low) else {
                missing_tables.push(table.clone());
                continue;
            };
            if !fk_set.contains(&t_low) {
                missing_from_fk_order.push(table.clone());
            }

            let mut col_stmt = db
                .conn
                .prepare(&format!("PRAGMA table_info(\"{table}\")"))
                .expect("pragma table_info");
            let sqlite_cols: Vec<String> = col_stmt
                .query_map([], |r| r.get::<_, String>(1))
                .expect("map col names")
                .collect::<std::result::Result<Vec<_>, _>>()
                .expect("collect col names");
            let sqlite_col_set: std::collections::BTreeSet<String> =
                sqlite_cols.iter().map(|c| c.to_lowercase()).collect();
            for col in sqlite_cols {
                if !pg_cols.contains(&col.to_lowercase()) {
                    missing_columns.push(format!("{table}.{col}"));
                }
            }
            for pg_col in pg_cols {
                if !sqlite_col_set.contains(pg_col) {
                    extra_pg_columns.push(format!("{table}.{pg_col}"));
                }
            }
        }

        assert!(
            missing_tables.is_empty()
                && missing_from_fk_order.is_empty()
                && missing_columns.is_empty()
                && extra_pg_columns.is_empty(),
            "SQLite vs PG schema mismatch:\n  missing_tables: {missing_tables:?}\n  missing_from_fk_order: {missing_from_fk_order:?}\n  missing_columns: {missing_columns:?}\n  extra_pg_columns: {extra_pg_columns:?}"
        );
    }

    #[test]
    fn pg_schema_contains_no_rust_tokens_and_starts_with_valid_sql_keywords() {
        let forbidden = ["self.conn", ")?;", "let _ =", ".execute("];
        for (name, sql) in [
            ("PG_SCHEMA_META_DDL", PG_SCHEMA_META_DDL),
            ("PG_CORE_SCHEMA_DDL", PG_CORE_SCHEMA_DDL),
        ] {
            for token in forbidden {
                assert!(
                    !sql.contains(token),
                    "{name} contains forbidden Rust token: {token}"
                );
            }

            let allowed = ["CREATE", "ALTER", "INSERT", "DROP", "DO", "SET", "COMMENT"];
            for (idx, raw_stmt) in sql.split(';').enumerate() {
                let stmt = raw_stmt
                    .lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty() && !l.starts_with("--"));
                let Some(first_line) = stmt else {
                    continue;
                };
                let first_word = first_line
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_uppercase();
                assert!(
                    allowed.contains(&first_word.as_str()),
                    "{name} statement #{idx} starts with unexpected token '{first_word}': {first_line}"
                );
            }
        }
    }
}
