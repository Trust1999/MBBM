use crate::models::common::datum_data::DatumData;
use crate::models::common::nachname_data::NachnameData;
use crate::models::common::vorname_data::VornameData;
use crate::models::media::common::email_data::EmailData;
use crate::models::media::common::geschlecht_data::GeschlechtData;
use crate::models::user::username_data::UserNameData;

pub struct UserIdData {
    user_id: uuid::Uuid,
}

pub struct UserData {
    user_id: Option<UserIdData>,
    username: Option<UserNameData>,
    vorname: Option<VornameData>,
    nachname: Option<NachnameData>,
    geschlecht: Option<GeschlechtData>,
    geburtstag: Option<DatumData>,
    email: Option<EmailData>,
}
