#[derive(Debug)]
enum Action {
    Attack,
    Heal(u32),
    CastSpell {
        name: String,
        cost: u32,
        damage: u32,
    },
    Flee,
}
#[derive(Debug)]
enum Status {
    Healthy,
    Poisoned(u32),
    Stunned,
}
struct Fighter {
    name: String,
    hp: u32,
    max_hp: u32,
    mana: u32,
    status: Status,
    weapon: Option<Weapon>,
}
#[derive(Debug)]
struct Weapon {
    name: String,
    bonus: u32,
}

impl Fighter {
    fn create(
        name: String,
        max_hp: u32,
        mana: u32,
        status: Status,
        weapon: Option<Weapon>,
    ) -> Fighter {
        Fighter {
            name,
            hp: max_hp,
            max_hp,
            mana,
            status,
            weapon,
        }
    }
    fn attack_power(&self) -> u32 {
        match &(self.weapon) {
            Some(w) => 5u32 + w.bonus,
            _ => 5u32,
        }
    }
    fn is_alive(&self) -> bool {
        self.hp > 0
    }
    fn apply_status(&mut self) -> bool {
        match self.status {
            Status::Healthy => {
                println!("{} is healty", self.name);
                true
            }
            Status::Poisoned(damage) => {
                self.hp = self.hp.saturating_sub(damage);
                println!("{} is poisoned", self.name);
                self.is_alive()
            }
            Status::Stunned => {
                println!("{} is Stunned", self.name);
                self.status = Status::Healthy;
                println!("{} is now healty", self.name);
                false
            }
        }
    }

    fn announce_weapon(&self) {
        if let Some(_) = self.weapon {
            println!("Weapon: {:?}", self.weapon)
        } else {
            ()
        }
    }

    fn describe_fighter(&self) {
        println!("Name: {}", self.name);
        self.announce_weapon();
        println!("Attack power: {}", self.attack_power());
        println!("Status: {:?}", self.status);
        println!("HP: {0}/{1}", self.hp, self.max_hp);
        println!("MN: {0}", self.mana);
    }
}

fn describe_spell(action: &Action) -> Option<String> {
    let Action::CastSpell { name, cost, damage } = action else {
        return None;
    };
    Some(format!("Used {name}! cost: {cost} damage: {damage}"))
}
fn perform(action: Action, actor: &mut Fighter, target: &mut Fighter) {
    match action {
        Action::Attack => {
            target.hp = target.hp.saturating_sub(actor.attack_power());
        }
        Action::Flee => {
            println!("{} tried to fleed", actor.name);
        }
        Action::Heal(heal) => {
            actor.hp = actor.hp + heal;
            actor.status = Status::Healthy;
            println!("{} healed and is now Healthy", actor.name);
        }
        Action::CastSpell {
            name: _,
            cost,
            damage,
        } => {
            let damage = if cost <= actor.mana { damage } else { 0u32 };
            target.hp = target.hp.saturating_sub(damage);
            actor.mana = actor.mana.saturating_sub(cost);
        }
    }
}
fn turn_summary(fighter1: &mut Fighter, fighter2: &mut Fighter, action: Action) {
    println!("\n\n\nTURN SUMMARY");
    if fighter1.apply_status() {
        println!("----PERFORMED----");
        match describe_spell(&action) {
            Some(s) => {
                println!("Spell:\n{:?}", s);
            }
            None => {
                println!("{0} performed {1:?}", fighter1.name, action);
            }
        }
        perform(action, fighter1, fighter2);
    }
    println!("---------------------");
    println!("-----CHARACTERS-----");
    println!("---------------------");

    fighter1.describe_fighter();
    println!("---------------------");
    fighter2.describe_fighter();
    println!("------END OF TURN------");
}

fn main() {
    let zangetsu = Weapon {
        name: String::from("Zangetsu"),
        bonus: 10,
    };
    let mut ichigo = Fighter::create(
        String::from("Ichigo"),
        100,
        1000,
        Status::Healthy,
        Some(zangetsu),
    );

    let mut aizen = Fighter::create(String::from("Aizen"), 100, 1000, Status::Healthy, None);
    let action = Action::Attack;
    turn_summary(&mut ichigo, &mut aizen, action);
    let action = Action::Heal(5);
    turn_summary(&mut aizen, &mut ichigo, action);
    aizen.status = Status::Poisoned(2);
    let action = Action::CastSpell {
        name: String::from("Hado 99"),
        cost: 200,
        damage: 20,
    };

    turn_summary(&mut ichigo, &mut aizen, action);
    aizen.status = Status::Stunned;
    let action = Action::Flee;
    turn_summary(&mut aizen, &mut ichigo, action);
}
