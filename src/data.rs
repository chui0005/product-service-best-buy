use crate::model::Product;
use crate::configuration::Settings;

pub fn fetch_products(_settings: &Settings) -> Vec<Product> {
    vec![
        Product {
            id: 1,
            name: "Samsung 65\" 4K UHD Smart TV".to_string(),
            price: 799.99,
            description: "Experience vivid color and sharp detail with this Samsung 65-inch 4K UHD Smart TV. Featuring HDR support and built-in streaming apps for effortless entertainment.".to_string(),
            image: "/Samsung_65.png".to_string()
        },
        Product {
            id: 2,
            name: "Apple AirPods Pro (2nd Generation)".to_string(),
            price: 299.99,
            description: "Immerse yourself in rich audio with Apple AirPods Pro. Featuring active noise cancellation, adaptive transparency, and a comfortable in-ear design.".to_string(),
            image: "/airpods_pro_2nd_gen.png".to_string()
        },
        Product {
            id: 3,
            name: "HP Pavilion 15.6\" Laptop".to_string(),
            price: 649.99,
            description: "Power through work and everyday tasks with the HP Pavilion laptop. Equipped with a fast processor, ample storage, and a vibrant 15.6-inch display.".to_string(),
            image: "/HP_Pavilion.png".to_string()
        },
        Product {
            id: 4,
            name: "Sony PlayStation 5 Console".to_string(),
            price: 599.99,
            description: "Experience lightning-fast loading and stunning visuals with the PlayStation 5. Enjoy immersive gaming with ray tracing and ultra-high-speed SSD performance.".to_string(),
            image: "/playstation_5.png".to_string()
        },
        Product {
            id: 5,
            name: "Logitech MX Master 3 Wireless Mouse".to_string(),
            price: 129.99,
            description: "Boost productivity with the Logitech MX Master 3. Designed for precision, comfort, and customizable controls across multiple devices.".to_string(),
            image: "/Logitech_MX_Master_3.png".to_string()
        },
        Product {
            id: 6,
            name: "Samsung Galaxy S24 Smartphone".to_string(),
            price: 999.99,
            description: "Stay connected with the Samsung Galaxy S24. Featuring a stunning AMOLED display, advanced camera system, and powerful performance.".to_string(),
            image: "/Samsung_Galaxy_S24.png".to_string()
        },
        Product {
            id: 7,
            name: "Bose QuietComfort Ultra Headphones".to_string(),
            price: 549.99,
            description: "Enjoy world-class noise cancellation with Bose QuietComfort headphones. Designed for all-day comfort and immersive sound quality.".to_string(),
            image: "/Bose_QuietComfort_Ultra.png".to_string()
        },
        Product {
            id: 8,
            name: "LG 27\" QHD IPS Monitor".to_string(),
            price: 349.99,
            description: "Enhance your workspace with this LG 27-inch QHD monitor. Featuring IPS technology for vibrant color and wide viewing angles.".to_string(),
            image: "/LG_Monitor.png".to_string()
        },
        Product {
            id: 9,
            name: "Canon EOS Rebel DSLR Camera".to_string(),
            price: 579.99,
            description: "Capture stunning photos and Full HD video with the Canon EOS Rebel camera. Ideal for beginners and photography enthusiasts.".to_string(),
            image: "/Canon_EOS_Rebel_DSLR.png".to_string()
        },
        Product {
            id: 10,
            name: "Insignia 10,000mAh Portable Power Bank".to_string(),
            price: 49.99,
            description: "Keep your devices charged on the go with this Insignia portable power bank. Compact design with fast USB charging support.".to_string(),
            image: "/Insignia_powerbank.png".to_string()
        }
    ]
}
