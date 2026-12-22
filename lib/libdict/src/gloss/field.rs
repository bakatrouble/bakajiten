//! Field-of-application tags as byte indices: one `u8` per JMdict `<field>` entity, stored as a plain `Vec<u8>` per sense. Same treatment as `pos` (`Pos`).

use serde::{Deserialize, Serialize};

mod names;
mod table;

pub use table::TABLE;

/// All `&...;` entities observed in JMdict `<field>` (96 total).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Field {
    /// `&Buddh;` — Buddhism
    Buddh,
    /// `&Christn;` — Christianity
    Christn,
    /// `&MA;` — martial arts
    MA,
    /// `&Shinto;` — Shinto
    Shinto,
    /// `&agric;` — agriculture
    Agric,
    /// `&anat;` — anatomy
    Anat,
    /// `&archeol;` — archeology
    Archeol,
    /// `&archit;` — architecture
    Archit,
    /// `&art;` — art, aesthetics
    Art,
    /// `&astron;` — astronomy
    Astron,
    /// `&audvid;` — audiovisual
    Audvid,
    /// `&aviat;` — aviation
    Aviat,
    /// `&baseb;` — baseball
    Baseb,
    /// `&biochem;` — biochemistry
    Biochem,
    /// `&biol;` — biology
    Biol,
    /// `&bot;` — botany
    Bot,
    /// `&boxing;` — boxing
    Boxing,
    /// `&bus;` — business
    Bus,
    /// `&cards;` — card games
    Cards,
    /// `&chem;` — chemistry
    Chem,
    /// `&chmyth;` — Chinese mythology
    Chmyth,
    /// `&civeng;` — civil engineering
    Civeng,
    /// `&cloth;` — clothing
    Cloth,
    /// `&comp;` — computing
    Comp,
    /// `&cryst;` — crystallography
    Cryst,
    /// `&dent;` — dentistry
    Dent,
    /// `&ecol;` — ecology
    Ecol,
    /// `&econ;` — economics
    Econ,
    /// `&elec;` — electricity, elec. eng.
    Elec,
    /// `&electr;` — electronics
    Electr,
    /// `&embryo;` — embryology
    Embryo,
    /// `&engr;` — engineering
    Engr,
    /// `&ent;` — entomology
    Ent,
    /// `&figskt;` — figure skating
    Figskt,
    /// `&film;` — film
    Film,
    /// `&finc;` — finance
    Finc,
    /// `&fish;` — fishing
    Fish,
    /// `&food;` — food, cooking
    Food,
    /// `&gardn;` — gardening, horticulture
    Gardn,
    /// `&genet;` — genetics
    Genet,
    /// `&geogr;` — geography
    Geogr,
    /// `&geol;` — geology
    Geol,
    /// `&geom;` — geometry
    Geom,
    /// `&go;` — go (game)
    Go,
    /// `&golf;` — golf
    Golf,
    /// `&gramm;` — grammar
    Gramm,
    /// `&grmyth;` — Greek mythology
    Grmyth,
    /// `&hanaf;` — hanafuda
    Hanaf,
    /// `&horse;` — horse racing
    Horse,
    /// `&internet;` — Internet
    Internet,
    /// `&jpmyth;` — Japanese mythology
    Jpmyth,
    /// `&kabuki;` — kabuki
    Kabuki,
    /// `&law;` — law
    Law,
    /// `&ling;` — linguistics
    Ling,
    /// `&logic;` — logic
    Logic,
    /// `&mahj;` — mahjong
    Mahj,
    /// `&manga;` — manga
    Manga,
    /// `&math;` — mathematics
    Math,
    /// `&mech;` — mechanical engineering
    Mech,
    /// `&med;` — medicine
    Med,
    /// `&met;` — meteorology
    Met,
    /// `&mil;` — military
    Mil,
    /// `&min;` — mineralogy
    Min,
    /// `&mining;` — mining
    Mining,
    /// `&motor;` — motorsport
    Motor,
    /// `&music;` — music
    Music,
    /// `&noh;` — noh
    Noh,
    /// `&ornith;` — ornithology
    Ornith,
    /// `&paleo;` — paleontology
    Paleo,
    /// `&pathol;` — pathology
    Pathol,
    /// `&pharm;` — pharmacology
    Pharm,
    /// `&phil;` — philosophy
    Phil,
    /// `&photo;` — photography
    Photo,
    /// `&physics;` — physics
    Physics,
    /// `&physiol;` — physiology
    Physiol,
    /// `&politics;` — politics
    Politics,
    /// `&print;` — printing
    Print,
    /// `&prowres;` — professional wrestling
    Prowres,
    /// `&psy;` — psychiatry
    Psy,
    /// `&psyanal;` — psychoanalysis
    Psyanal,
    /// `&psych;` — psychology
    Psych,
    /// `&rail;` — railway
    Rail,
    /// `&rommyth;` — Roman mythology
    Rommyth,
    /// `&shogi;` — shogi
    Shogi,
    /// `&ski;` — skiing
    Ski,
    /// `&sports;` — sports
    Sports,
    /// `&stat;` — statistics
    Stat,
    /// `&stockm;` — stock market
    Stockm,
    /// `&sumo;` — sumo
    Sumo,
    /// `&surg;` — surgery
    Surg,
    /// `&telec;` — telecommunications
    Telec,
    /// `&tradem;` — trademark
    Tradem,
    /// `&tv;` — television
    Tv,
    /// `&vet;` — veterinary terms
    Vet,
    /// `&vidg;` — video games
    Vidg,
    /// `&zool;` — zoology
    Zool,
}

impl Field {
    /// Entity to variant, via the table.
    pub fn from_entity(tag: &str) -> Option<Self> {
        TABLE
            .iter()
            .position(|&e| e == tag)
            .and_then(|i| u8::try_from(i).ok())
            .and_then(Self::from_index)
    }

    /// Discriminant to variant. Single place where table order meets
    /// discriminant order.
    pub fn from_index(i: u8) -> Option<Self> {
        Some(match i {
            0 => Self::Buddh,
            1 => Self::Christn,
            2 => Self::MA,
            3 => Self::Shinto,
            4 => Self::Agric,
            5 => Self::Anat,
            6 => Self::Archeol,
            7 => Self::Archit,
            8 => Self::Art,
            9 => Self::Astron,
            10 => Self::Audvid,
            11 => Self::Aviat,
            12 => Self::Baseb,
            13 => Self::Biochem,
            14 => Self::Biol,
            15 => Self::Bot,
            16 => Self::Boxing,
            17 => Self::Bus,
            18 => Self::Cards,
            19 => Self::Chem,
            20 => Self::Chmyth,
            21 => Self::Civeng,
            22 => Self::Cloth,
            23 => Self::Comp,
            24 => Self::Cryst,
            25 => Self::Dent,
            26 => Self::Ecol,
            27 => Self::Econ,
            28 => Self::Elec,
            29 => Self::Electr,
            30 => Self::Embryo,
            31 => Self::Engr,
            32 => Self::Ent,
            33 => Self::Figskt,
            34 => Self::Film,
            35 => Self::Finc,
            36 => Self::Fish,
            37 => Self::Food,
            38 => Self::Gardn,
            39 => Self::Genet,
            40 => Self::Geogr,
            41 => Self::Geol,
            42 => Self::Geom,
            43 => Self::Go,
            44 => Self::Golf,
            45 => Self::Gramm,
            46 => Self::Grmyth,
            47 => Self::Hanaf,
            48 => Self::Horse,
            49 => Self::Internet,
            50 => Self::Jpmyth,
            51 => Self::Kabuki,
            52 => Self::Law,
            53 => Self::Ling,
            54 => Self::Logic,
            55 => Self::Mahj,
            56 => Self::Manga,
            57 => Self::Math,
            58 => Self::Mech,
            59 => Self::Med,
            60 => Self::Met,
            61 => Self::Mil,
            62 => Self::Min,
            63 => Self::Mining,
            64 => Self::Motor,
            65 => Self::Music,
            66 => Self::Noh,
            67 => Self::Ornith,
            68 => Self::Paleo,
            69 => Self::Pathol,
            70 => Self::Pharm,
            71 => Self::Phil,
            72 => Self::Photo,
            73 => Self::Physics,
            74 => Self::Physiol,
            75 => Self::Politics,
            76 => Self::Print,
            77 => Self::Prowres,
            78 => Self::Psy,
            79 => Self::Psyanal,
            80 => Self::Psych,
            81 => Self::Rail,
            82 => Self::Rommyth,
            83 => Self::Shogi,
            84 => Self::Ski,
            85 => Self::Sports,
            86 => Self::Stat,
            87 => Self::Stockm,
            88 => Self::Sumo,
            89 => Self::Surg,
            90 => Self::Telec,
            91 => Self::Tradem,
            92 => Self::Tv,
            93 => Self::Vet,
            94 => Self::Vidg,
            95 => Self::Zool,
            _ => return None,
        })
    }

    /// Variant to entity.
    pub fn entity(self) -> &'static str {
        TABLE[self as usize]
    }

    /// Fold raw entity strings into index bytes. Takes an iterator
    /// so callers never allocate a `Vec<String>` just to convert
    /// (borrow parser output or string literals directly). Returns
    /// the bytes plus the unknown tags (borrowed — pack fails loudly
    /// on these, same as `pos`).
    pub fn from_strs<'a>(tags: impl IntoIterator<Item = &'a str>) -> (Vec<Self>, Vec<&'a str>) {
        let mut out = Vec::new();
        let mut unknown = Vec::new();
        for tag in tags {
            match Self::from_entity(tag) {
                Some(v) => out.push(v),
                None => unknown.push(tag),
            }
        }
        (out, unknown)
    }
}
