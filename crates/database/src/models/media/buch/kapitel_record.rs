struct KapitelIdRecord {
    kapitel: uuid::Uuid,
}

pub struct KapitelRecord {
    id: KapitelIdRecord,
    kapitel_nummer: Option<usize>,
    name: Option<String>,
    seiten: Option<usize>,
}
