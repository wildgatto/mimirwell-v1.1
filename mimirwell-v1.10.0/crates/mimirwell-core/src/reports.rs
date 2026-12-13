use crate::db::Database;
use crate::error::Result;
use crate::models::AccountType;
use std::path::Path;

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn wrap_printable_html(title: &str, subtitle: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>{title}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #0f172a; max-width: 960px; margin: 28px auto; padding: 0 20px; }}
  h1 {{ margin-bottom: 4px; font-size: 24px; }}
  .sub {{ color: #475569; font-size: 13px; margin-bottom: 20px; }}
  .kpi-row {{ display: flex; gap: 14px; flex-wrap: wrap; margin-bottom: 20px; }}
  .kpi {{ border: 1px solid #cbd5e1; border-radius: 8px; padding: 10px 14px; min-width: 170px; background: #f8fafc; }}
  .kpi .lbl {{ font-size: 11px; text-transform: uppercase; color: #64748b; }}
  .kpi .val {{ font-size: 20px; font-weight: 700; margin-top: 2px; }}
  table {{ width: 100%; border-collapse: collapse; margin: 12px 0 24px 0; font-size: 13px; }}
  th, td {{ border-bottom: 1px solid #e2e8f0; padding: 7px 8px; text-align: left; }}
  th {{ background: #f1f5f9; font-weight: 600; }}
  .num {{ text-align: right; font-family: ui-monospace, SFMono-Regular, Menlo, monospace; }}
  @media print {{ body {{ margin: 0; }} }}
</style>
</head>
<body>
<h1>{title}</h1>
<div class="sub">{subtitle}</div>
{body}
</body>
</html>"#,
        title = html_escape(title),
        subtitle = html_escape(subtitle),
        body = body,
    )
}

pub fn export_financial_report(
    db: &Database,
    report_type: &str,
    format: &str,
    year: i32,
    path: &Path,
) -> Result<String> {
    let generated = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
    let is_csv = format.eq_ignore_ascii_case("csv");

    match report_type {
        "net_worth" => {
            let summary = db.get_command_center_summary(None)?;
            let tree = db.get_account_tree(false, None)?;
            let mut rows = Vec::new();
            for n in &tree {
                if matches!(n.account.account_type, AccountType::Asset | AccountType::Liability | AccountType::Equity) {
                    rows.push((
                        format!("{}{}", "  ".repeat(n.depth), n.account.name),
                        n.account.account_type.as_str().to_string(),
                        n.account.owner.clone(),
                        n.usd_rolled_up_balance.round_dp(2),
                    ));
                }
            }

            if is_csv {
                let mut wtr = csv::Writer::from_path(path)?;
                wtr.write_record(["Account", "Type", "Owner", "Balance_USD"])?;
                for (name, ty, owner, bal) in &rows {
                    wtr.write_record([name.trim(), ty, owner, &bal.to_string()])?;
                }
                wtr.flush()?;
            } else {
                let mut body = format!(
                    "<div class='kpi-row'>
                      <div class='kpi'><div class='lbl'>Total Assets</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Total Liabilities</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Net Worth</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Liquid Net Worth</div><div class='val'>${}</div></div>
                    </div>
                    <table><thead><tr><th>Account</th><th>Type</th><th>Owner</th><th class='num'>Balance (USD)</th></tr></thead><tbody>",
                    summary.total_assets.round_dp(2),
                    summary.total_liabilities.round_dp(2),
                    summary.net_worth.round_dp(2),
                    summary.liquid_net_worth.round_dp(2),
                );
                for (name, ty, owner, bal) in &rows {
                    body.push_str(&format!(
                        "<tr><td>{}</td><td>{}</td><td>{}</td><td class='num'>${}</td></tr>",
                        html_escape(name), html_escape(ty), html_escape(owner), bal
                    ));
                }
                body.push_str("</tbody></table>");
                let html = wrap_printable_html("MimirWell — Net Worth Statement", &format!("Generated {generated}"), &body);
                std::fs::write(path, html)?;
            }
            crate::restrict_file_perms(path);
            Ok(format!("Net Worth Statement exported to {}", path.display()))
        }
        "pnl" => {
            let sankey = db.get_cash_flow_sankey(12)?;
            if is_csv {
                let mut wtr = csv::Writer::from_path(path)?;
                wtr.write_record(["Group", "Category", "Amount_12M_USD"])?;
                for n in &sankey.nodes {
                    if n.group == "income" || n.group == "expense" || n.group == "savings" {
                        wtr.write_record([&n.group, &n.label, &n.amount.to_string()])?;
                    }
                }
                wtr.flush()?;
            } else {
                let mut body = format!(
                    "<div class='kpi-row'>
                      <div class='kpi'><div class='lbl'>12M Total Income</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>12M Total Expenses</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>12M Net Savings</div><div class='val'>${}</div></div>
                    </div>
                    <table><thead><tr><th>Section</th><th>Category</th><th class='num'>Amount (USD)</th></tr></thead><tbody>",
                    sankey.total_income, sankey.total_expenses, sankey.net_savings
                );
                for n in &sankey.nodes {
                    if n.group == "income" || n.group == "expense" || n.group == "savings" {
                        body.push_str(&format!(
                            "<tr><td>{}</td><td>{}</td><td class='num'>${}</td></tr>",
                            html_escape(&n.group), html_escape(&n.label), n.amount
                        ));
                    }
                }
                body.push_str("</tbody></table>");
                let html = wrap_printable_html(
                    "MimirWell — Income & Expense Statement (P&L)",
                    &format!("Trailing 12 Months | Generated {generated}"),
                    &body,
                );
                std::fs::write(path, html)?;
            }
            crate::restrict_file_perms(path);
            Ok(format!("Income & Expense P&L exported to {}", path.display()))
        }
        "form8949" | "form_8949" => {
            let tax = db.get_annual_tax_summary(year)?;
            if is_csv {
                let mut wtr = csv::Writer::from_path(path)?;
                wtr.write_record([
                    "Part",
                    "Box",
                    "Description (1a)",
                    "Date Acquired (1b)",
                    "Date Sold (1c)",
                    "Proceeds (1d)",
                    "Cost Basis (1e)",
                    "Adj Code (1f)",
                    "Adjustment (1g)",
                    "Gain or Loss (1h)",
                    "Account",
                ])?;
                for d in &tax.disposals {
                    let part = if d.is_long_term { "Part II (Long-Term)" } else { "Part I (Short-Term)" };
                    let box_c = if d.form_8949_box.is_empty() {
                        if d.is_long_term { "D" } else { "A" }
                    } else {
                        d.form_8949_box.as_str()
                    };
                    let desc = format!("{} sh {}", d.shares.round_dp(4), d.ticker);
                    let acq = if d.acquired_date.is_empty() { "VARIOUS" } else { d.acquired_date.as_str() };
                    let adj_code = if !d.wash_sale_disallowed.is_zero() { "W" } else { "" };
                    let adj_amt = d.wash_sale_disallowed.to_string();
                    let pr = d.proceeds.to_string();
                    let cb = d.cost_basis.to_string();
                    let rg = d.realized_gain.to_string();
                    wtr.write_record([
                        part,
                        box_c,
                        desc.as_str(),
                        acq,
                        d.disposed_date.as_str(),
                        pr.as_str(),
                        cb.as_str(),
                        adj_code,
                        adj_amt.as_str(),
                        rg.as_str(),
                        d.account_name.as_str(),
                    ])?;
                }
                wtr.flush()?;
            } else {
                let st_rows: Vec<_> = tax.disposals.iter().filter(|d| !d.is_long_term).collect();
                let lt_rows: Vec<_> = tax.disposals.iter().filter(|d| d.is_long_term).collect();
                let render_part = |title: &str, rows: Vec<&crate::models::LotDisposalRecord>| -> String {
                    let mut s = format!(
                        "<h2>{title}</h2><table><thead><tr><th>Box</th><th>Description (1a)</th><th>Acquired (1b)</th><th>Sold (1c)</th><th class='num'>Proceeds (1d)</th><th class='num'>Cost Basis (1e)</th><th>Code</th><th class='num'>Wash Adj (1g)</th><th class='num'>Gain/Loss (1h)</th></tr></thead><tbody>"
                    );
                    if rows.is_empty() {
                        s.push_str("<tr><td colspan='9'>No disposals in this category.</td></tr>");
                    } else {
                        for d in &rows {
                            let box_c = if d.form_8949_box.is_empty() {
                                if d.is_long_term { "D" } else { "A" }
                            } else {
                                d.form_8949_box.as_str()
                            };
                            let acq = if d.acquired_date.is_empty() { "VARIOUS" } else { d.acquired_date.as_str() };
                            let code = if !d.wash_sale_disallowed.is_zero() { "W" } else { "—" };
                            s.push_str(&format!(
                                "<tr><td>{}</td><td><b>{}</b> ({} sh)</td><td>{}</td><td>{}</td><td class='num'>${}</td><td class='num'>${}</td><td>{}</td><td class='num'>${}</td><td class='num'>${}</td></tr>",
                                html_escape(box_c),
                                html_escape(&d.ticker),
                                d.shares.round_dp(4),
                                html_escape(acq),
                                html_escape(&d.disposed_date),
                                d.proceeds,
                                d.cost_basis,
                                code,
                                d.wash_sale_disallowed,
                                d.realized_gain
                            ));
                        }
                    }
                    s.push_str("</tbody></table>");
                    s
                };
                let body = format!(
                    "<div class='kpi-row'>
                      <div class='kpi'><div class='lbl'>Short-Term Net</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Long-Term Net</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Ord. Income Offset ($3k Cap)</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Loss Carryforward to {}</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Est. 3.8% NIIT (Form 8960)</div><div class='val'>${}</div></div>
                    </div>{}{}",
                    tax.short_term_realized_gain,
                    tax.long_term_realized_gain,
                    tax.ordinary_income_offset,
                    year + 1,
                    tax.next_year_loss_carryforward,
                    tax.niit_38_est,
                    render_part("Part I — Short-Term Capital Gains &amp; Losses (Held &le; 1 Year)", st_rows),
                    render_part("Part II — Long-Term Capital Gains &amp; Losses (Held &gt; 1 Year)", lt_rows)
                );
                let html = wrap_printable_html(
                    &format!("MimirWell — {year} IRS Form 8949 / Schedule D Worksheet"),
                    &format!("Tax Lot Disposals, $3k Loss Cap & Carryforward | Generated {generated}"),
                    &body,
                );
                std::fs::write(path, html)?;
            }
            crate::restrict_file_perms(path);
            Ok(format!("Form 8949 ({year}) exported to {}", path.display()))
        }
        _ => {
            let tax = db.get_annual_tax_summary(year)?;
            if is_csv {
                let mut wtr = csv::Writer::from_path(path)?;
                wtr.write_record(["Date", "Account", "Ticker", "Shares", "Proceeds", "CostBasis", "RealizedGain", "Term", "AcquiredDate", "Form8949Box"])?;
                for d in &tax.disposals {
                    let sh = d.shares.to_string();
                    let pr = d.proceeds.to_string();
                    let cb = d.cost_basis.to_string();
                    let rg = d.realized_gain.to_string();
                    wtr.write_record([
                        d.disposed_date.as_str(),
                        d.account_name.as_str(),
                        d.ticker.as_str(),
                        sh.as_str(),
                        pr.as_str(),
                        cb.as_str(),
                        rg.as_str(),
                        if d.is_long_term { "Long-Term" } else { "Short-Term" },
                        d.acquired_date.as_str(),
                        d.form_8949_box.as_str(),
                    ])?;
                }
                wtr.flush()?;
            } else {
                let mut body = format!(
                    "<div class='kpi-row'>
                      <div class='kpi'><div class='lbl'>Dividend Income</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Interest Income</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Short-Term Realized</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Long-Term Realized</div><div class='val'>${}</div></div>
                      <div class='kpi'><div class='lbl'>Ord. Loss Offset / Carryfwd</div><div class='val'>${} / ${}</div></div>
                      <div class='kpi'><div class='lbl'>Est. 3.8% NIIT</div><div class='val'>${}</div></div>
                    </div>
                    <h2>Realized Capital Gains &amp; Lot Disposals ({year})</h2>
                    <table><thead><tr><th>Date</th><th>Account</th><th>Ticker</th><th>Acquired</th><th>Box</th><th class='num'>Shares</th><th class='num'>Proceeds</th><th class='num'>Cost Basis</th><th class='num'>Realized Gain</th><th>Term</th></tr></thead><tbody>",
                    tax.dividend_income, tax.interest_income, tax.short_term_realized_gain, tax.long_term_realized_gain, tax.ordinary_income_offset, tax.next_year_loss_carryforward, tax.niit_38_est
                );
                for d in &tax.disposals {
                    body.push_str(&format!(
                        "<tr><td>{}</td><td>{}</td><td><b>{}</b></td><td>{}</td><td>{}</td><td class='num'>{}</td><td class='num'>${}</td><td class='num'>${}</td><td class='num'>${}</td><td>{}</td></tr>",
                        html_escape(&d.disposed_date),
                        html_escape(&d.account_name),
                        html_escape(&d.ticker),
                        html_escape(if d.acquired_date.is_empty() { "VARIOUS" } else { &d.acquired_date }),
                        html_escape(if d.form_8949_box.is_empty() { if d.is_long_term { "D" } else { "A" } } else { &d.form_8949_box }),
                        d.shares,
                        d.proceeds,
                        d.cost_basis,
                        d.realized_gain,
                        if d.is_long_term { "Long-Term" } else { "Short-Term" }
                    ));
                }
                if tax.disposals.is_empty() {
                    body.push_str("<tr><td colspan='10'>No lot disposals recorded for this tax year.</td></tr>");
                }
                body.push_str("</tbody></table>");
                let html = wrap_printable_html(
                    &format!("MimirWell — {year} Annual Tax Summary"),
                    &format!("Dividends, Interest, Realized Gains, Loss Carryforward & NIIT | Generated {generated}"),
                    &body,
                );
                std::fs::write(path, html)?;
            }
            crate::restrict_file_perms(path);
            Ok(format!("Annual Tax Summary ({year}) exported to {}", path.display()))
        }
    }
}

pub fn export_advisor_html_snapshot(db: &Database, path: &Path) -> Result<String> {
    let summary = db.get_command_center_summary(None)?;
    let accounts = db.list_accounts()?;
    let rollups = db.get_investment_rollups()?;
    let bills = db.list_recurring_bills()?;
    let policies = db.list_insurance_policies()?;
    let gaps = db.check_insurance_coverage_gaps()?;
    let docs = db.list_estate_documents()?;
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();

    let mut html = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>MimirWell — Read-Only Spouse &amp; Advisor Snapshot</title><style>body{{font-family:system-ui,sans-serif;max-width:980px;margin:24px auto;padding:0 16px;color:#0f172a;line-height:1.45}}h1,h2{{border-bottom:1px solid #cbd5e1;padding-bottom:6px}}.kpis{{display:grid;grid-template-columns:repeat(4,1fr);gap:12px;margin:16px 0}}.kpi{{background:#f8fafc;border:1px solid #cbd5e1;border-radius:8px;padding:12px}}.kpi span{{font-size:12px;color:#475569;display:block}}.kpi strong{{font-size:20px}}table{{width:100%;border-collapse:collapse;margin:12px 0 24px}}th,td{{border:1px solid #e2e8f0;padding:8px;text-align:left;font-size:13px}}th{{background:#f1f5f9}}.warn{{color:#b45309;font-weight:600}}</style></head><body><h1>MimirWell — Read-Only Spouse &amp; Advisor Snapshot</h1><p>Generated: {now} (100% Offline Snapshot)</p><div class=\"kpis\"><div class=\"kpi\"><span>Net Worth</span><strong>${}</strong></div><div class=\"kpi\"><span>Liquid Net Worth</span><strong>${}</strong></div><div class=\"kpi\"><span>Total Assets</span><strong>${}</strong></div><div class=\"kpi\"><span>Total Liabilities</span><strong>${}</strong></div></div>",
        summary.net_worth, summary.liquid_net_worth, summary.total_assets, summary.total_liabilities
    );

    html.push_str("<h2>1. Accounts &amp; Beneficiaries</h2><table><tr><th>Account</th><th>Type</th><th>Owner</th><th>Tax Bucket</th><th>Beneficiary / POD</th></tr>");
    for a in accounts.iter().filter(|a| !a.hidden && !a.closed) {
        let ben = if a.beneficiary.is_empty() { "—" } else { &a.beneficiary };
        html.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(&a.name), html_escape(a.account_type.as_str()), html_escape(&a.owner), html_escape(a.tax_bucket.as_str()), html_escape(ben)));
    }
    html.push_str("</table><h2>2. Investment Portfolio Rollups</h2><table><tr><th>Account</th><th>Market Value</th><th>Cost Basis</th><th>Unrealized Gain</th><th>Est. Div/yr</th><th>Weighted ER</th></tr>");
    for r in rollups {
        html.push_str(&format!("<tr><td>{}</td><td>${}</td><td>${}</td><td>${}</td><td>${}</td><td>{:.2}%</td></tr>",
            html_escape(&r.full_path), r.market_value, r.cost_basis, r.unrealized_gain, r.est_annual_dividend, r.weighted_expense_ratio_pct));
    }
    html.push_str("</table><h2>3. Insurance Policies &amp; Coverage</h2><table><tr><th>Type</th><th>Provider</th><th>Policy #</th><th>Coverage</th><th>Premium/yr</th><th>Renewal</th></tr>");
    for p in policies {
        html.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>${}</td><td>${}</td><td>{}</td></tr>",
            html_escape(&p.policy_type), html_escape(&p.provider), html_escape(&p.policy_number), p.coverage_amount, p.annual_premium, html_escape(&p.renewal_date)));
    }
    html.push_str("</table>");
    if !gaps.is_empty() {
        html.push_str("<ul>");
        for g in gaps {
            html.push_str(&format!("<li class=\"warn\">[{}] {}</li>", html_escape(&g.category), html_escape(&g.message)));
        }
        html.push_str("</ul>");
    }
    html.push_str("<h2>4. Recurring Bills</h2><table><tr><th>Bill</th><th>Amount</th><th>Cadence (Days)</th><th>Next Due</th></tr>");
    for b in bills.iter().filter(|b| !b.is_income) {
        html.push_str(&format!("<tr><td>{}</td><td>${}</td><td>{}</td><td>{}</td></tr>", html_escape(&b.description), b.amount, b.cadence_days, html_escape(&b.next_due_date)));
    }
    html.push_str("</table><h2>5. ICE Estate Binder Documents</h2><table><tr><th>Document</th><th>Category</th><th>Location</th><th>Verified</th></tr>");
    for d in docs {
        html.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>", html_escape(&d.title), html_escape(&d.category), html_escape(&d.location), if d.verified { "Yes" } else { "Pending" }));
    }
    html.push_str("</table></body></html>");
    std::fs::write(path, html)?;
    crate::restrict_file_perms(path);
    Ok(format!("Read-only advisor snapshot exported to {}", path.display()))
}
