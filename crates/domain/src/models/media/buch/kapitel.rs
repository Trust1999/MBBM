struct KapitelId {
    kapitel: uuid::Uuid,
}

pub struct Kapitel {
    id: KapitelId,
    kapitel_nummer: Option<usize>,
    name: Option<String>,
    seiten: Option<usize>,
}
