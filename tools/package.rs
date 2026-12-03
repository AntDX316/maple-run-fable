mod site;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    site::build()
}
