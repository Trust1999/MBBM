use crate::models::common::geschlecht::Geschlecht;
use crate::models::common::nachname::Nachname;
use crate::models::common::vorname::Vorname;

pub struct CharakterId {
    charakter_id: uuid::Uuid,
}

pub struct Charakter {
    charakter_id: CharakterId,
    vorname: Vorname,
    nachname: Nachname,
    geschlecht: Geschlecht,
}
