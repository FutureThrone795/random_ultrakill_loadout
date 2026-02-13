use rand::RngExt;
use rand::rngs::ThreadRng;
use rand::seq::IndexedRandom;

//////////////////////////////
// SETTINGS
//////////////////////////////

const WEAPON_COUNT: usize = 5;

#[derive(Clone, Copy)]
enum Variant {
    HasAlt(&'static str, &'static str),
    NoAlt(&'static str)
}

impl Variant {
    fn get_random_version(&self, rng: &mut ThreadRng) -> &'static str {
        match self {
            Variant::HasAlt(a, b) => {
                if rng.random_bool(0.5) {
                    return *a;
                } else {
                    return *b;
                }
            },
            Variant::NoAlt(a) => {
                return *a;
            }
        }
    }
}

const REVOLVERS: [Variant; 3] = [
    Variant::HasAlt("Piercer Revolver", "Slab Piercer"), 
    Variant::HasAlt("Marksman Revolver", "Slab Marksman"), 
    Variant::HasAlt("Sharpshooter Revolver", "Slab Sharpshooter")];

const SHOTGUNS: [Variant; 3] = [
    Variant::HasAlt("Core Eject Shotgun", "Core Eject Jackhammer"), 
    Variant::HasAlt("Pump Shotgun", "Pump Jackhammer"), 
    Variant::HasAlt("Sawed-On Shotgun", "Sawed-On Jackhammer")];

const NAILGUNS: [Variant; 3] = [
    Variant::HasAlt("Attractor Nailgun", "Attractor Sawblade Launcher"), 
    Variant::HasAlt("Overheat Nailgun", "Overheart Sawblade Launcher"), 
    Variant::HasAlt("JumpStart Nailgun", "JumpStart Sawblade Launcher")];

const RAILCANNONS: [Variant; 3] = [
    Variant::NoAlt("Electric Railcannon"), 
    Variant::NoAlt("Screwdriver Railcannon"), 
    Variant::NoAlt("Malicious Railcannon")];

const ROCKET_LAUNCHERS: [Variant; 3] = [
    Variant::NoAlt("Freezeframe Rocket Launcher"), 
    Variant::NoAlt("S.R.S. Cannon"), 
    Variant::NoAlt("Firestarter Rocket Launcher")];

fn main() {
    let mut total_list: Vec<Variant> = REVOLVERS.to_vec();
    total_list.append(&mut SHOTGUNS.to_vec());
    total_list.append(&mut NAILGUNS.to_vec());
    total_list.append(&mut RAILCANNONS.to_vec());
    total_list.append(&mut ROCKET_LAUNCHERS.to_vec());
    
    let mut rng = rand::rng();

    // Using these two functions is not the fastest way to do this but it is easy
    // I need to get a WEAPON_COUNT number of entries from total_list that are non-repeating and in order (from the original list)
    let mut loadout_variants: Vec<&Variant> = total_list.sample(&mut rng, WEAPON_COUNT).collect();
    loadout_variants.sort_by_key(|&x| total_list.iter().position(|y| std::ptr::eq(x, y))); 
    
    let loadout: Vec<&str> = loadout_variants.iter().map(|x| x.get_random_version(&mut rng)).collect();

    println!("Randomly Generated ULTRAKILL Loadout:");
    for weapon in loadout {
        println!("\t- {}", weapon);
    }
}
