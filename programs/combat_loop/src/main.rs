struct entity {
    id: u32,
    player_status: bool,
    level: u32,
    hp: i32,
    max_health: i32,
    attack: i32,
    defense: i32,
    inventory: [Item; 1],
    name: String,
    current_inventory_index: usize,
}

struct Item {
    id: u32,
    name: String,
    effect: u32,
    value: i32,
}

impl entity {
    fn create(
        id: u32,
        name: String,
        player_status: bool,
        level: u32,
        max_health: i32,
        attack: i32,
        defense: i32,
        inventory: [Item; 1],
    ) -> entity {
        entity {
            id,
            player_status,
            level,
            hp: max_health,
            max_health,
            attack,
            defense,
            inventory,
            name,
            current_inventory_index: 0,
        }
    }
    fn damage(&mut self, attack: i32) {
        if attack <= self.defense {
            self.hp = self.hp - 1;
        } else {
            self.hp = self.hp - attack + self.defense;
        }
    }
    fn heal(&mut self, heal: i32) {
        self.hp = self.hp + heal;
    }
    /*



    something worth mentioning happened when
    creating this method, the item argument has
    the ownership over the Item instance it stores
    until the following line is  reached: self.inventory[self.current_inventory_index] = item;

    so, the Item instance is now owned by the
    inventory attribute of the Entity instance
    the methid was called upon

    this is a direct consequence of structs NOT
    implenting the copy trait directly

     */
    fn equip(&mut self, item: Item) {
        if self.current_inventory_index < 10 {
            self.inventory[self.current_inventory_index] = item;
            if self.inventory[self.current_inventory_index].effect == 1 {
                self.hp = self.hp + self.inventory[self.current_inventory_index].value;
            } else if self.inventory[self.current_inventory_index].effect == 2 {
                self.attack = self.attack + self.inventory[self.current_inventory_index].value;
            } else if self.inventory[self.current_inventory_index].effect == 3 {
                self.defense = self.defense + self.inventory[self.current_inventory_index].value;
            }
        }
        self.current_inventory_index = self.current_inventory_index + 1;
    }

    fn display_info(&self) {
        println!("-------------");
        println!("{}", self.name.to_uppercase());
        println!("-------------");
        println!("id: {}", self.id);
        println!("level: {}", self.level);
        println!("HP: {0}/{1}", self.hp, self.max_health);
        println!("attack: {}", self.attack);
        println!("defense: {}", self.defense);
        if self.player_status {
            println!("status: player");
        } else {
            println!("status: enemy");
        }
    }
    fn is_alive(&self) -> bool {
        self.hp > 0
    }
}

fn main() {
    let mut id_generator = 1;
    let mut item_generator = 1;

    let mut character = entity::create(
        id_generator,
        String::from("Gumi"),
        true,
        1,
        100,
        10,
        5,
        [Item {
            id: item_generator,
            name: String::from("ring"),
            effect: 1,
            value: 20,
        }],
    );
    id_generator = id_generator + 1;
    item_generator = item_generator + 1;
    let mut goblin = entity::create(
        id_generator,
        String::from("goblin"),
        false,
        1,
        100,
        10,
        5,
        [Item {
            id: item_generator,
            name: String::from("dagger"),
            effect: 2,
            value: 5,
        }],
    );
    loop {
        goblin.damage(character.attack);
        if !goblin.is_alive() {
            break;
        }
        character.damage(goblin.attack);
        if !character.is_alive() {
            break;
        }
    }
    character.display_info();
    goblin.display_info();
}
