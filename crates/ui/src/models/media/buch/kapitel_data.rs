struct KapitelIdData {
    kapitel: uuid::Uuid,
}

pub struct KapitelData {
    id: KapitelIdData,
    kapitel_nummer: Option<usize>,
    name: Option<String>,
    seiten: Option<usize>,
}
