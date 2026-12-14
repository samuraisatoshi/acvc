use std::collections::BTreeMap;

use acvc_domain::{
    Hash, IdemKey, KeyedInsert, Result, StoredTrial, Trial, TrialStore, metrics_digest,
};
use rusqlite::{Connection, OptionalExtension, params};

use crate::error::sql_err;
use crate::graph::Graph;
use crate::recall::{body_of, upsert_recall};
use crate::variants::load_variant;

impl TrialStore for Graph {
    fn insert_trial(&self, trial: &Trial, now: i64) -> Result<Hash> {
        let id = trial.id();
        let nonce = nonce_of(trial)?;
        let variant = trial.variant.to_hex();
        self.write("insert trial", |tx| {
            require_variant(tx, &variant)?;
            if trial_exists(tx, &id)? {
                return Ok(id);
            }
            insert_rows(tx, trial, &id, nonce, None, now)?;
            Ok(id)
        })
    }

    // Lookup and insert share one write transaction. obsidian-vault/13-Formal-Specs/CD-ACVC-23/review/REVIEW.md
    fn insert_keyed_trial(&self, trial: &Trial, key: &IdemKey, now: i64) -> Result<KeyedInsert> {
        let id = trial.id();
        let nonce = nonce_of(trial)?;
        let variant = trial.variant.to_hex();
        let digest = metrics_digest(&trial.metrics).to_hex();
        self.write("insert keyed trial", |tx| {
            require_variant(tx, &variant)?;
            let owned: Option<(String, String, i64, i64)> = tx
                .query_row(
                    "SELECT id, metrics_digest, nonce, created_at FROM trials WHERE variant = ?1 AND idem_key = ?2",
                    params![variant, key.as_str()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()
                .map_err(|err| sql_err(err, "keyed trial lookup"))?;
            if let Some((owner, owner_digest, owner_nonce, created_at)) = owned {
                if owner_digest != digest {
                    return Err(acvc_domain::coded(
                        &acvc_domain::IDEMPOTENCY_CONFLICT,
                        "the key already holds other metrics",
                    )
                    .ctx("variant", &variant)
                    .ctx("key", key.as_str())
                    .ctx("stored_trial", owner));
                }
                let stored = load_trial(tx, &trial.variant, &owner, owner_nonce, created_at)?;
                return Ok(KeyedInsert::Duplicate {
                    id: stored.trial.id(),
                    stored,
                });
            }
            insert_rows(tx, trial, &id, nonce, Some((key, &digest)), now)?;
            Ok(KeyedInsert::Stored(id))
        })
    }

    fn trials_of(&self, variant: &Hash) -> Result<Vec<StoredTrial>> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare("SELECT id, nonce, created_at FROM trials WHERE variant = ?1 ORDER BY created_at DESC, id DESC")
            .map_err(|err| sql_err(err, "trials"))?;
        let rows = stmt
            .query_map([variant.to_hex()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                ))
            })
            .map_err(|err| sql_err(err, "trials"))?;
        let header: Vec<(String, i64, i64)> = rows
            .collect::<rusqlite::Result<_>>()
            .map_err(|err| sql_err(err, "trials"))?;
        header
            .into_iter()
            .map(|(id, nonce, created_at)| load_trial(&conn, variant, &id, nonce, created_at))
            .collect()
    }

    fn reject(&self, variant: &Hash, reason: &str, now: i64) -> Result<()> {
        if reason.trim().is_empty() {
            return Err(acvc_domain::coded(
                &acvc_domain::INVALID_INPUT,
                "rejection reason is empty",
            ));
        }
        self.write("reject", |tx| {
            let stored = load_variant(tx, &variant.to_hex())?;
            tx.execute(
                "INSERT INTO rejections(variant, reason, created_at) VALUES (?1, ?2, ?3) ON CONFLICT(variant) DO UPDATE SET reason = excluded.reason, created_at = excluded.created_at",
                params![variant.to_hex(), reason, now],
            )
            .map_err(|err| sql_err(err, "reject"))?;
            upsert_recall(
                tx,
                &variant.to_hex(),
                &stored.campaign,
                &body_of(&stored.variant, Some(reason)),
            )?;
            Ok(())
        })
    }

    fn rejection_of(&self, variant: &Hash) -> Result<Option<String>> {
        let conn = self.lock()?;
        match conn.query_row(
            "SELECT reason FROM rejections WHERE variant = ?1",
            [variant.to_hex()],
            |row| row.get(0),
        ) {
            Ok(reason) => Ok(Some(reason)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(err) => Err(sql_err(err, "rejection")),
        }
    }
}

fn nonce_of(trial: &Trial) -> Result<i64> {
    i64::try_from(trial.nonce).map_err(|_| {
        acvc_domain::coded(
            &acvc_domain::INVALID_INPUT,
            "trial nonce does not fit sqlite",
        )
    })
}

fn require_variant(conn: &Connection, variant: &str) -> Result<()> {
    let exists: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM variants WHERE id = ?1",
            [variant],
            |row| row.get(0),
        )
        .map_err(|err| sql_err(err, "trial variant"))?;
    if exists == 0 {
        return Err(
            acvc_domain::coded(&acvc_domain::VARIANT_NOT_FOUND, "variant not found")
                .ctx("variant", variant),
        );
    }
    Ok(())
}

fn trial_exists(conn: &Connection, id: &Hash) -> Result<bool> {
    let already: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM trials WHERE id = ?1",
            [id.to_hex()],
            |row| row.get(0),
        )
        .map_err(|err| sql_err(err, "trial lookup"))?;
    Ok(already > 0)
}

fn insert_rows(
    conn: &Connection,
    trial: &Trial,
    id: &Hash,
    nonce: i64,
    keyed: Option<(&IdemKey, &str)>,
    now: i64,
) -> Result<()> {
    let (key, digest) = match keyed {
        Some((key, digest)) => (Some(key.as_str()), Some(digest)),
        None => (None, None),
    };
    conn.execute(
        "INSERT INTO trials(id, variant, nonce, created_at, idem_key, metrics_digest) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id.to_hex(), trial.variant.to_hex(), nonce, now, key, digest],
    )
    .map_err(|err| sql_err(err, "insert trial"))?;
    for (name, value) in &trial.metrics {
        conn.execute(
            "INSERT INTO trial_metrics(trial, name, value) VALUES (?1, ?2, ?3)",
            params![id.to_hex(), name, acvc_domain::canonical_metric(*value)],
        )
        .map_err(|err| sql_err(err, "insert trial metric"))?;
    }
    Ok(())
}

fn load_trial(
    conn: &Connection,
    variant: &Hash,
    id: &str,
    nonce: i64,
    created_at: i64,
) -> Result<StoredTrial> {
    let nonce = u64::try_from(nonce).map_err(|_| {
        acvc_domain::coded(&acvc_domain::INTEGRITY_FAILURE, "stored nonce is negative")
            .ctx("trial", id)
    })?;
    let mut stmt = conn
        .prepare("SELECT name, value FROM trial_metrics WHERE trial = ?1 ORDER BY name")
        .map_err(|err| sql_err(err, "trial metrics"))?;
    let rows = stmt
        .query_map([id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })
        .map_err(|err| sql_err(err, "trial metrics"))?;
    let pairs: Vec<(String, f64)> = rows
        .collect::<rusqlite::Result<_>>()
        .map_err(|err| sql_err(err, "trial metrics"))?;
    let trial = Trial {
        variant: *variant,
        nonce,
        metrics: pairs.into_iter().collect::<BTreeMap<_, _>>(),
    };
    if trial.id().to_hex() != id {
        return Err(acvc_domain::coded(
            &acvc_domain::INTEGRITY_FAILURE,
            "stored trial id does not match canonical id",
        )
        .ctx("trial", id));
    }
    Ok(StoredTrial { trial, created_at })
}
