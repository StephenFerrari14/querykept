use tera::Tera;

pub fn init_templates() -> Tera {
    Tera::new("templates/**/*").expect("Error initializing templates")
}
