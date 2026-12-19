use crate::db_conn::params;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::db::Database;
use crate::error::Result as MimirResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRecord {
    pub id: String,
    pub name: String,
    pub entity_type: String,
    pub ein_masked: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustModelRecord {
    pub id: String,
    pub trust_name: String,
    pub trust_type: String,
    pub initial_principal: Decimal,
    pub annual_distribution_pct: f64,
    pub grantor: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QsbsLotRecord {
    pub id: String,
    pub issuer: String,
    pub acquired_date: String,
    pub cost_basis: Decimal,
    pub shares: Decimal,
    pub is_c_corp: bool,
    pub notes: String,
}

fn parse_dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO)
}

impl Database {
    // ── Entities ──────────────────────────────────────────────────────────────

    pub fn list_entities(&self) -> MimirResult<Vec<EntityRecord>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, name, entity_type, ein_masked, notes FROM entities ORDER BY name ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(EntityRecord {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    entity_type: row.get(2)?,
                    ein_masked: row.get(3)?,
                    notes: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_entity(&self, rec: &EntityRecord) -> MimirResult<()> {
        let id = if rec.id.trim().is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            rec.id.clone()
        };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO entities (id, name, entity_type, ein_masked, notes)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               entity_type = excluded.entity_type,
               ein_masked = excluded.ein_masked,
               notes = excluded.notes",
            params![id, rec.name, rec.entity_type, rec.ein_masked, rec.notes],
        )?;
        Ok(())
    }

    pub fn delete_entity(&self, id: &str) -> MimirResult<()> {
        let conn = &self.conn;
        conn.execute("UPDATE accounts SET entity_id = '' WHERE entity_id = ?1", params![id])?;
        conn.execute("DELETE FROM entities WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn assign_account_entity(&self, account_id: &str, entity_id: &str) -> MimirResult<()> {
        let conn = &self.conn;
        conn.execute(
            "UPDATE accounts SET entity_id = ?1 WHERE id = ?2",
            params![entity_id, account_id],
        )?;
        Ok(())
    }

    // ── Trust Models ──────────────────────────────────────────────────────────

    pub fn list_trust_models(&self) -> MimirResult<Vec<TrustModelRecord>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, trust_name, trust_type, initial_principal, annual_distribution_pct, grantor, notes
             FROM trust_models ORDER BY trust_name ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let principal_str: String = row.get(3)?;
                Ok(TrustModelRecord {
                    id: row.get(0)?,
                    trust_name: row.get(1)?,
                    trust_type: row.get(2)?,
                    initial_principal: parse_dec(&principal_str),
                    annual_distribution_pct: row.get(4)?,
                    grantor: row.get(5)?,
                    notes: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_trust_model(&self, rec: &TrustModelRecord) -> MimirResult<()> {
        let id = if rec.id.trim().is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            rec.id.clone()
        };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO trust_models (id, trust_name, trust_type, initial_principal, annual_distribution_pct, grantor, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               trust_name = excluded.trust_name,
               trust_type = excluded.trust_type,
               initial_principal = excluded.initial_principal,
               annual_distribution_pct = excluded.annual_distribution_pct,
               grantor = excluded.grantor,
               notes = excluded.notes",
            params![
                id,
                rec.trust_name,
                rec.trust_type,
                rec.initial_principal.to_string(),
                rec.annual_distribution_pct,
                rec.grantor,
                rec.notes,
            ],
        )?;
        Ok(())
    }

    pub fn delete_trust_model(&self, id: &str) -> MimirResult<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM trust_models WHERE id = ?1", params![id])?;
        Ok(())
    }

    // ── QSBS Lots ─────────────────────────────────────────────────────────────

    pub fn list_qsbs_lots(&self) -> MimirResult<Vec<QsbsLotRecord>> {
        let conn = &self.conn;
        let mut stmt = conn.prepare(
            "SELECT id, issuer, acquired_date, cost_basis, shares, is_c_corp, notes
             FROM qsbs_lots ORDER BY acquired_date ASC",
        )?;
        let rows = stmt
            .query_map([], |row| {
                let basis_str: String = row.get(3)?;
                let shares_str: String = row.get(4)?;
                let is_c_corp_int: i64 = row.get(5)?;
                Ok(QsbsLotRecord {
                    id: row.get(0)?,
                    issuer: row.get(1)?,
                    acquired_date: row.get(2)?,
                    cost_basis: parse_dec(&basis_str),
                    shares: parse_dec(&shares_str),
                    is_c_corp: is_c_corp_int != 0,
                    notes: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn upsert_qsbs_lot(&self, rec: &QsbsLotRecord) -> MimirResult<()> {
        let id = if rec.id.trim().is_empty() {
            uuid::Uuid::new_v4().to_string()
        } else {
            rec.id.clone()
        };
        let conn = &self.conn;
        conn.execute(
            "INSERT INTO qsbs_lots (id, issuer, acquired_date, cost_basis, shares, is_c_corp, notes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
               issuer = excluded.issuer,
               acquired_date = excluded.acquired_date,
               cost_basis = excluded.cost_basis,
               shares = excluded.shares,
               is_c_corp = excluded.is_c_corp,
               notes = excluded.notes",
            params![
                id,
                rec.issuer,
                rec.acquired_date,
                rec.cost_basis.to_string(),
                rec.shares.to_string(),
                if rec.is_c_corp { 1 } else { 0 },
                rec.notes,
            ],
        )?;
        Ok(())
    }

    pub fn delete_qsbs_lot(&self, id: &str) -> MimirResult<()> {
        let conn = &self.conn;
        conn.execute("DELETE FROM qsbs_lots WHERE id = ?1", params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_trust_qsbs_crud_roundtrip() {
        let db = Database::open_in_memory().unwrap();

        let ent = EntityRecord {
            id: "ent-1".into(),
            name: "Acme Holdings LLC".into(),
            entity_type: "llc".into(),
            ein_masked: "**-***1234".into(),
            notes: "Operating LLC".into(),
        };
        db.upsert_entity(&ent).unwrap();
        let ents = db.list_entities().unwrap();
        assert_eq!(ents.len(), 1);
        assert_eq!(ents[0].name, "Acme Holdings LLC");

        let trust = TrustModelRecord {
            id: "tr-1".into(),
            trust_name: "Family Revocable Trust".into(),
            trust_type: "revocable".into(),
            initial_principal: Decimal::from(500_000),
            annual_distribution_pct: 4.0,
            grantor: "Primary".into(),
            notes: "".into(),
        };
        db.upsert_trust_model(&trust).unwrap();
        let trusts = db.list_trust_models().unwrap();
        assert_eq!(trusts.len(), 1);
        assert_eq!(trusts[0].initial_principal, Decimal::from(500_000));

        let qsbs = QsbsLotRecord {
            id: "q-1".into(),
            issuer: "Example Tech Inc".into(),
            acquired_date: "2022-03-15".into(),
            cost_basis: Decimal::from(50_000),
            shares: Decimal::from(10_000),
            is_c_corp: true,
            notes: "Sec 1202".into(),
        };
        db.upsert_qsbs_lot(&qsbs).unwrap();
        let lots = db.list_qsbs_lots().unwrap();
        assert_eq!(lots.len(), 1);
        assert!(lots[0].is_c_corp);

        db.delete_entity("ent-1").unwrap();
        db.delete_trust_model("tr-1").unwrap();
        db.delete_qsbs_lot("q-1").unwrap();
        assert!(db.list_entities().unwrap().is_empty());
        assert!(db.list_trust_models().unwrap().is_empty());
        assert!(db.list_qsbs_lots().unwrap().is_empty());
    }
}
