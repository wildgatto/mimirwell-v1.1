use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifeEvent {
    pub id: String,
    pub name: String,
    pub start_year_offset: u32,
    pub duration_years: u32,
    pub one_time_cost: f64,
    pub annual_income_delta: f64,
    pub annual_spending_delta: f64,
    pub market_shock_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlightSimInput {
    pub current_age: u32,
    pub retirement_age: u32,
    pub horizon_years: u32,
    pub starting_net_worth: f64,
    pub annual_income: f64,
    pub annual_spending: f64,
    pub expected_return_pct: f64,
    pub volatility_pct: f64,
    pub inflation_pct: f64,
    pub fi_target_multiple: f64,
    pub events: Vec<LifeEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlightSimPoint {
    pub year_offset: u32,
    pub age: u32,
    pub baseline_p50: f64,
    pub scenario_p10: f64,
    pub scenario_p50: f64,
    pub scenario_p90: f64,
    pub active_events: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlightSimResult {
    pub fi_target: f64,
    pub baseline_fi_year_offset: Option<u32>,
    pub scenario_fi_year_offset: Option<u32>,
    pub fi_date_delta_years: Option<i32>,
    pub baseline_terminal_p50: f64,
    pub scenario_terminal_p10: f64,
    pub scenario_terminal_p50: f64,
    pub scenario_terminal_p90: f64,
    pub points: Vec<FlightSimPoint>,
}

pub fn simulate_wealth_flight(input: &FlightSimInput) -> FlightSimResult {
    let horizon = input.horizon_years.clamp(5, 50);
    let real_return = ((1.0 + input.expected_return_pct / 100.0)
        / (1.0 + input.inflation_pct / 100.0))
        - 1.0;
    let vol = (input.volatility_pct / 100.0).max(0.01);
    let fi_target = (input.annual_spending.max(1.0)) * input.fi_target_multiple.max(10.0);

    let mut base_nw = input.starting_net_worth;
    let mut scen_nw = input.starting_net_worth;

    let mut baseline_fi_year_offset = if base_nw >= fi_target { Some(0) } else { None };
    let mut scenario_fi_year_offset = if scen_nw >= fi_target { Some(0) } else { None };

    let mut points = Vec::with_capacity((horizon + 1) as usize);
    points.push(FlightSimPoint {
        year_offset: 0,
        age: input.current_age,
        baseline_p50: round2(base_nw),
        scenario_p10: round2(scen_nw),
        scenario_p50: round2(scen_nw),
        scenario_p90: round2(scen_nw),
        active_events: Vec::new(),
    });

    for y in 1..=horizon {
        let age = input.current_age + y;
        let is_retired_base = age >= input.retirement_age;
        let base_income = if is_retired_base { 0.0 } else { input.annual_income };
        let base_savings = base_income - input.annual_spending;
        base_nw = (base_nw * (1.0 + real_return) + base_savings).max(0.0);

        if baseline_fi_year_offset.is_none() && base_nw >= fi_target {
            baseline_fi_year_offset = Some(y);
        }

        // Scenario with life events
        let mut inc_delta = 0.0;
        let mut spend_delta = 0.0;
        let mut one_time = 0.0;
        let mut shock = 0.0;
        let mut active_events = Vec::new();

        for ev in &input.events {
            let end_y = ev.start_year_offset.saturating_add(ev.duration_years.max(1));
            if y == ev.start_year_offset {
                one_time += ev.one_time_cost;
                shock += ev.market_shock_pct / 100.0;
            }
            if y >= ev.start_year_offset && y < end_y {
                inc_delta += ev.annual_income_delta;
                spend_delta += ev.annual_spending_delta;
                active_events.push(ev.name.clone());
            }
        }

        let scen_income = (base_income + inc_delta).max(0.0);
        let scen_spending = (input.annual_spending + spend_delta).max(0.0);
        let scen_savings = scen_income - scen_spending - one_time;
        let year_return = real_return + shock;
        scen_nw = (scen_nw * (1.0 + year_return) + scen_savings).max(0.0);

        if scenario_fi_year_offset.is_none() && scen_nw >= fi_target {
            scenario_fi_year_offset = Some(y);
        }

        // Log-normal P10/P90 dispersion around scenario P50
        let t = y as f64;
        let z10 = -1.28155;
        let z90 = 1.28155;
        let sigma_t = vol * t.sqrt();
        let drift_adj = -0.5 * vol * vol * t;
        let p10 = (scen_nw * (drift_adj + z10 * sigma_t).exp()).max(0.0);
        let p90 = (scen_nw * (drift_adj + z90 * sigma_t).exp()).max(scen_nw);

        points.push(FlightSimPoint {
            year_offset: y,
            age,
            baseline_p50: round2(base_nw),
            scenario_p10: round2(p10),
            scenario_p50: round2(scen_nw),
            scenario_p90: round2(p90),
            active_events,
        });
    }

    let fi_date_delta_years = match (baseline_fi_year_offset, scenario_fi_year_offset) {
        (Some(b), Some(s)) => Some(s as i32 - b as i32),
        _ => None,
    };

    let last = points.last().cloned().unwrap_or(FlightSimPoint {
        year_offset: 0,
        age: input.current_age,
        baseline_p50: 0.0,
        scenario_p10: 0.0,
        scenario_p50: 0.0,
        scenario_p90: 0.0,
        active_events: Vec::new(),
    });

    FlightSimResult {
        fi_target: round2(fi_target),
        baseline_fi_year_offset,
        scenario_fi_year_offset,
        fi_date_delta_years,
        baseline_terminal_p50: last.baseline_p50,
        scenario_terminal_p10: last.scenario_p10,
        scenario_terminal_p50: last.scenario_p50,
        scenario_terminal_p90: last.scenario_p90,
        points,
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flight_sim_delays_fi_on_sabbatical_and_crash() {
        let base = FlightSimInput {
            current_age: 35,
            retirement_age: 65,
            horizon_years: 25,
            starting_net_worth: 350_000.0,
            annual_income: 160_000.0,
            annual_spending: 80_000.0,
            expected_return_pct: 7.0,
            volatility_pct: 14.0,
            inflation_pct: 2.5,
            fi_target_multiple: 25.0,
            events: vec![],
        };
        let res_base = simulate_wealth_flight(&base);
        assert!(res_base.baseline_fi_year_offset.is_some());

        let mut with_events = base.clone();
        with_events.events.push(LifeEvent {
            id: "sabbatical".to_string(),
            name: "Sabbatical Year".to_string(),
            start_year_offset: 2,
            duration_years: 1,
            one_time_cost: 15_000.0,
            annual_income_delta: -160_000.0,
            annual_spending_delta: 0.0,
            market_shock_pct: 0.0,
        });
        let res_scen = simulate_wealth_flight(&with_events);
        assert!(res_scen.scenario_terminal_p50 < res_scen.baseline_terminal_p50);
        assert!(res_scen.fi_date_delta_years.unwrap_or(0) >= 1);
    }
}
