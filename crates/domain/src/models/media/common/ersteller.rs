use crate::models::common::nachname::Nachname;
use crate::models::common::vorname::Vorname;

pub struct ErstellerId {
    ersteller_id: uuid::Uuid,
}

struct Ersteller {
    ersteller_id: ErstellerId,
    vorname: Option<Vorname>,
    nachname: Option<Nachname>,
    name: Option<String>,
}
