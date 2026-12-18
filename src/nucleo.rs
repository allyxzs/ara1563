//! Trademark notebook core: readiness checklist over the user's own notes.
//! No official search, no filing, not legal advice.
use crate::json::escape;

#[derive(Clone, Debug)]
pub struct Mark {
    pub name: String,
    pub classes: String,
    pub goods: String,
    pub status: String,
    pub searched_exact: bool,
    pub searched_similar: bool,
    pub classes_defined: bool,
    pub owner_defined: bool,
    pub specimen_ready: bool,
    pub conflicts_resolved: bool,
    pub conflicts_count: i64,
    pub renewal_date: String,
}
#[derive(Clone, Debug)]
pub struct Input {
    pub reference_date: String,
    pub marks: Vec<Mark>,
}
#[derive(Clone, Debug)]
pub struct Kpi {
    pub label_key: String,
    pub value: String,
}
#[derive(Clone, Debug)]
pub struct Item {
    pub label: String,
    pub tag_key: String,
    pub value: String,
    pub note: String,
    pub pct: f64,
}
#[derive(Clone, Debug)]
pub struct Summary {
    pub kpis: Vec<Kpi>,
    pub items: Vec<Item>,
    pub actions: Vec<String>,
    pub summary: String,
    pub readiness: Vec<i64>,
}

fn mark(
    name: &str,
    classes: &str,
    goods: &str,
    status: &str,
    flags: [bool; 6],
    conflicts: i64,
    renewal: &str,
) -> Mark {
    Mark {
        name: name.into(),
        classes: classes.into(),
        goods: goods.into(),
        status: status.into(),
        searched_exact: flags[0],
        searched_similar: flags[1],
        classes_defined: flags[2],
        owner_defined: flags[3],
        specimen_ready: flags[4],
        conflicts_resolved: flags[5],
        conflicts_count: conflicts,
        renewal_date: renewal.into(),
    }
}

pub fn demo_input() -> Input {
    Input {
        reference_date: "2026-12-18".into(),
        marks: vec![
            mark(
                "NOVA LUME",
                "35, 42",
                "branding studio services",
                "searching",
                [true, true, true, true, true, true],
                0,
                "",
            ),
            mark(
                "ORBE CAFÉ",
                "30, 43",
                "coffee and café services",
                "searching",
                [true, false, true, true, false, false],
                1,
                "",
            ),
            mark(
                "VELA NORTE",
                "25",
                "clothing",
                "registered",
                [true, true, true, true, true, true],
                0,
                "2027-03-15",
            ),
            mark(
                "MARÉ ALTA",
                "",
                "surf school",
                "idea",
                [false, false, false, false, false, false],
                2,
                "",
            ),
        ],
    }
}

/// Days since civil epoch (Howard Hinnant's algorithm), for date diffs.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn parse_date(s: &str) -> Option<i64> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 {
        return None;
    }
    Some(days_from_civil(
        p[0].parse().ok()?,
        p[1].parse().ok()?,
        p[2].parse().ok()?,
    ))
}

pub fn readiness(m: &Mark) -> i64 {
    let checks = [
        m.searched_exact,
        m.searched_similar,
        m.classes_defined,
        m.owner_defined,
        m.specimen_ready,
        m.conflicts_resolved,
    ];
    let done = checks.iter().filter(|c| **c).count() as i64;
    let mut score = done * 100 / 6;
    if !m.conflicts_resolved {
        score -= m.conflicts_count * 10;
    }
    score.clamp(0, 100)
}
pub fn band(score: i64, m: &Mark) -> &'static str {
    if m.conflicts_count > 0 && !m.conflicts_resolved && score < 50 {
        "blocked"
    } else if score >= 90 {
        "ready"
    } else if score >= 55 {
        "almost"
    } else {
        "early"
    }
}

pub fn assess(inp: &Input) -> Result<Summary, String> {
    if inp.marks.is_empty() {
        return Err("marks must not be empty".into());
    }
    let ref_days = parse_date(&inp.reference_date).ok_or("reference_date must be YYYY-MM-DD")?;
    let mut rows: Vec<(&Mark, i64)> = Vec::new();
    for m in &inp.marks {
        if m.name.trim().is_empty() || m.conflicts_count < 0 {
            return Err("each mark needs a name and conflicts_count >= 0".into());
        }
        if !["idea", "searching", "filed", "registered", "opposed"].contains(&m.status.as_str()) {
            return Err(format!("unknown status {}", m.status));
        }
        rows.push((m, readiness(m)));
    }
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    let ready = rows.iter().filter(|(_, s)| *s >= 90).count();
    let mean = rows.iter().map(|(_, s)| *s).sum::<i64>() as f64 / rows.len() as f64;
    let conflicts: i64 = inp
        .marks
        .iter()
        .filter(|m| !m.conflicts_resolved)
        .map(|m| m.conflicts_count)
        .sum();
    let mut actions: Vec<String> = Vec::new();
    let push = |a: &str, actions: &mut Vec<String>| {
        if !actions.iter().any(|x| x == a) {
            actions.push(a.to_string());
        }
    };
    for m in &inp.marks {
        if !m.searched_exact {
            push("search_exact", &mut actions);
        }
        if !m.searched_similar {
            push("search_similar", &mut actions);
        }
        if !m.classes_defined {
            push("define_classes", &mut actions);
        }
        if !m.owner_defined {
            push("define_owner", &mut actions);
        }
        if !m.specimen_ready {
            push("prepare_specimen", &mut actions);
        }
        if !m.conflicts_resolved && m.conflicts_count > 0 {
            push("resolve_conflicts", &mut actions);
        }
        if let Some(rd) = parse_date(&m.renewal_date) {
            if rd - ref_days <= 180 && rd >= ref_days {
                push("renew_soon", &mut actions);
            }
        }
    }
    push("attorney_review", &mut actions);
    let items = rows
        .iter()
        .map(|(m, s)| Item {
            label: m.name.clone(),
            tag_key: band(*s, m).to_string(),
            value: format!("{}%", s),
            note: format!(
                "{} · classes {} · {}",
                m.status,
                if m.classes.is_empty() {
                    "?"
                } else {
                    &m.classes
                },
                m.goods
            ),
            pct: *s as f64,
        })
        .collect();
    Ok(Summary {
        kpis: vec![
            Kpi {
                label_key: "k_marks".into(),
                value: format!("{}", inp.marks.len()),
            },
            Kpi {
                label_key: "k_ready".into(),
                value: format!("{}", ready),
            },
            Kpi {
                label_key: "k_avg".into(),
                value: format!("{:.0}", mean),
            },
            Kpi {
                label_key: "k_conflicts".into(),
                value: format!("{}", conflicts),
            },
        ],
        items,
        actions,
        summary: format!(
            "{} marks · {} ready · mean readiness {:.0}% · {} open conflicts",
            inp.marks.len(),
            ready,
            mean,
            conflicts
        ),
        readiness: rows.iter().map(|(_, s)| *s).collect(),
    })
}

pub fn summary_json(s: &Summary) -> String {
    let kpis: Vec<String> = s
        .kpis
        .iter()
        .map(|k| {
            format!(
                "{{\"label_key\":\"{}\",\"value\":\"{}\"}}",
                k.label_key,
                escape(&k.value)
            )
        })
        .collect();
    let items: Vec<String> = s
        .items
        .iter()
        .map(|i| {
            format!(
        "{{\"label\":\"{}\",\"tag_key\":\"{}\",\"value\":\"{}\",\"note\":\"{}\",\"pct\":{:.1}}}",
        escape(&i.label), i.tag_key, escape(&i.value), escape(&i.note), i.pct)
        })
        .collect();
    let actions: Vec<String> = s.actions.iter().map(|a| format!("\"{}\"", a)).collect();
    format!(
        "{{\"kpis\":[{}],\"items\":[{}],\"actions\":[{}],\"summary\":\"{}\"}}",
        kpis.join(","),
        items.join(","),
        actions.join(","),
        escape(&s.summary)
    )
}
