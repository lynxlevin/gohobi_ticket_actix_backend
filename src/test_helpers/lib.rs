pub mod factory;

pub mod web_push_types {
    // NOTE: WebPushの内容をinterceptして確かめるため。testsがdomain_servicesに直接依存するのを避ける。
    pub use domain_services::web_push::{Message, MessageType};
}
