use super::{Merged, js};

fn emit_senses(senses: &[(Vec<String>, Vec<String>)]) -> String {
    let mut parts = Vec::with_capacity(senses.len());
    for (entities, glosses) in senses {
        let pos = entities
            .iter()
            .map(|e| js(e))
            .collect::<Vec<_>>()
            .join(", ");
        let gloss = glosses
            .iter()
            .map(|g| {
                format!(
                    "{{\"lang\": \"ja\", \"gender\": null, \"typ\": null, \"text\": {}}}",
                    js(g)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        parts.push(format!(
            "{{\"stagk\": [], \"stagr\": [], \"pos\": [{pos}], \"xref\": [], \"ant\": [], \
             \"field\": [], \"misc\": [], \"info\": [], \"sources\": [], \"glosses\": [{gloss}]}}"
        ));
    }
    parts.join(", ")
}

pub(super) fn emit_entry(i: usize, m: &Merged) -> String {
    let kanji = m
        .keb
        .iter()
        .map(|k| format!("{{\"keb\": {}, \"info\": [], \"priorities\": []}}", js(k)))
        .collect::<Vec<_>>()
        .join(", ");
    let readings = m
        .reb
        .iter()
        .map(|r| {
            format!(
                "{{\"reb\": {}, \"nokanji\": false, \"restricted_to\": [], \"info\": [], \
                 \"priorities\": []}}",
                js(r)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let syn = m.syn.iter().map(|s| js(s)).collect::<Vec<_>>().join(", ");
    let hyp = m.hyp.iter().map(|s| js(s)).collect::<Vec<_>>().join(", ");
    format!(
        "{{\"ent_seq\": {i}, \"kanji\": [{kanji}], \"readings\": [{readings}], \
         \"senses\": [{}], \"translations\": [], \"synonyms\": [{syn}], \
         \"hypernyms\": [{hyp}], \"source\": {}}}",
        emit_senses(&m.senses),
        js(m.source)
    )
}

pub(super) const WN_POS_N: &str = "&n;";
