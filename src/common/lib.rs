#[cfg(feature = "db")]
pub mod db;
// refactor: testとgohobi_ticketから共用できる、server系のcrateに移すのがいいかも
#[cfg(feature = "redis")]
pub mod redis;
