//! Combinatorial recipe registry for the Loom of Worlds.
//!
//! Each recipe maps (input_a, input_b, node_nature) → (output, amount_multiplier).
//! Every output comes from exactly one recipe.
//!
//! Tier 1 (3 recipes): Base × Base → Confluence. Needs 1 completed pattern.
//! Tier 2 (3 recipes): Confluence × Base → Reaction product. Needs 8.
//! Tier 3 (1 recipe): Reaction × Reaction → Woven Reality. Needs 15.
use std::collections::HashMap;
use std::sync::OnceLock;

use super::types::{NodeNature, Resource};

/// Normalize key so (a, b) and (b, a) map to the same entry.
fn normalize_key(a: Resource, b: Resource, nature: NodeNature) -> (Resource, Resource, NodeNature) {
    if (a as u8) <= (b as u8) {
        (a, b, nature)
    } else {
        (b, a, nature)
    }
}

/// Cached O(1) recipe lookup table, built once on first access.
fn recipe_map() -> &'static HashMap<(Resource, Resource, NodeNature), usize> {
    static MAP: OnceLock<HashMap<(Resource, Resource, NodeNature), usize>> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for (i, r) in all_recipes().iter().enumerate() {
            let key = normalize_key(r.input_a, r.input_b, r.node_nature);
            m.insert(key, i);
        }
        m
    })
}

/// A single recipe definition.
#[derive(Debug, Clone)]
pub struct Recipe {
    pub input_a: Resource,
    pub input_b: Resource,
    pub node_nature: NodeNature,
    pub output: Resource,
    /// Multiplier applied to the minimum input flow rate to determine output rate.
    /// e.g. 0.5 means 1/hr input → 0.5/hr output.
    pub amount: f64,
    pub tier: u8,
}

impl Recipe {
    const fn new(
        input_a: Resource,
        input_b: Resource,
        node_nature: NodeNature,
        output: Resource,
        amount: f64,
        tier: u8,
    ) -> Self {
        Self {
            input_a,
            input_b,
            node_nature,
            output,
            amount,
            tier,
        }
    }
}

/// Returns the complete static recipe registry (cached after first call).
///
/// 7 exclusive recipes — each output produced by exactly one recipe.
/// T1: 3 confluences, T2: 3 reaction products, T3: 1 reality (from two T2 products).
pub fn all_recipes() -> &'static [Recipe] {
    static REGISTRY: OnceLock<Vec<Recipe>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        use NodeNature::*;
        use Resource::*;

        vec![
            // ── Tier 1: Base × Base → Confluences ──
            Recipe::new(Ember, VoidEssence, Heat, ForgedLight, 1.0, 1),
            Recipe::new(Memory, Silence, Pattern, EchoGlass, 1.0, 1),
            Recipe::new(Silence, Resonance, Stillness, StillbornSong, 1.0, 1),
            // ── Tier 2: Confluence × Base → Reaction Products ──
            Recipe::new(StillbornSong, Ember, Heat, CondensedEmber, 1.0, 2),
            Recipe::new(ForgedLight, Memory, Form, EmberEcho, 1.0, 2),
            Recipe::new(EchoGlass, VoidEssence, Void, PurifiedVoid, 1.0, 2),
            // ── Tier 3: Reaction × Reaction → Woven Reality ──
            Recipe::new(PurifiedVoid, EmberEcho, Vibration, WovenReality, 1.0, 3),
        ]
    })
}

/// Find the recipe for two inputs, in either order, and a node nature.
pub fn find_recipe(a: Resource, b: Resource, nature: NodeNature) -> Option<Recipe> {
    let key = normalize_key(a, b, nature);
    recipe_map().get(&key).map(|&i| all_recipes()[i].clone())
}

/// Returns all recipes that produce a given resource.
#[allow(dead_code)] // Used only by the simulator and tests
pub fn recipes_producing(output: Resource) -> Vec<Recipe> {
    all_recipes()
        .iter()
        .filter(|r| r.output == output)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use NodeNature::*;
    use Resource::*;

    #[test]
    fn test_recipe_count_is_seven() {
        let recipes = all_recipes();
        assert_eq!(
            recipes.len(),
            7,
            "Expected 7 recipes, got {}",
            recipes.len()
        );
    }

    #[test]
    fn test_recipe_count_by_tier() {
        let count = |tier| all_recipes().iter().filter(|r| r.tier == tier).count();
        assert_eq!((count(1), count(2), count(3)), (3, 3, 1));
    }

    #[test]
    fn test_woven_reality_is_made_at_tier_3_and_never_used() {
        let producers = recipes_producing(WovenReality);
        assert_eq!(producers.len(), 1);
        assert_eq!(producers[0].tier, 3);
        assert!(all_recipes()
            .iter()
            .all(|r| r.input_a != WovenReality && r.input_b != WovenReality));
    }

    #[test]
    fn test_no_duplicate_recipes() {
        // Two recipes with the same inputs and nature would share one map entry.
        assert_eq!(recipe_map().len(), all_recipes().len());
    }

    #[test]
    fn test_primary_confluences_are_reachable() {
        // The three primary confluence recipes must exist
        assert!(
            find_recipe(Ember, VoidEssence, Heat).map(|r| r.output) == Some(ForgedLight),
            "Primary ForgedLight recipe missing"
        );
        assert!(
            find_recipe(Memory, Silence, Pattern).map(|r| r.output) == Some(EchoGlass),
            "Primary EchoGlass recipe missing"
        );
        assert!(
            find_recipe(Silence, Resonance, Stillness).map(|r| r.output) == Some(StillbornSong),
            "Primary StillbornSong recipe missing"
        );
    }

    #[test]
    fn test_all_amounts_positive() {
        for r in all_recipes() {
            assert!(
                r.amount > 0.0,
                "Recipe amount must be positive: {:?}",
                r.output
            );
        }
    }

    #[test]
    fn test_recipes_producing_forged_light() {
        let producers = recipes_producing(ForgedLight);
        assert_eq!(
            producers.len(),
            1,
            "ForgedLight should be producible via exactly one recipe"
        );
    }

    // ── find_recipe ───────────────────────────────────────────────────────────

    #[test]
    fn test_find_recipe_returns_full_recipe_struct() {
        let recipe = find_recipe(Ember, VoidEssence, Heat);
        assert!(
            recipe.is_some(),
            "primary ForgedLight recipe should be found"
        );
        let r = recipe.unwrap();
        assert_eq!(r.output, ForgedLight);
        assert_eq!(r.tier, 1);
        assert!((r.amount - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_find_recipe_commutative() {
        let ab = find_recipe(Ember, VoidEssence, Heat);
        let ba = find_recipe(VoidEssence, Ember, Heat);
        assert!(ab.is_some());
        assert!(ba.is_some());
        assert_eq!(ab.unwrap().output, ba.unwrap().output);
    }

    #[test]
    fn test_find_recipe_returns_none_for_no_match() {
        let result = find_recipe(WovenReality, WovenReality, Heat);
        assert!(result.is_none());
    }

    // ── tier 3 recipe presence ────────────────────────────────────────────────

    #[test]
    fn test_tier3_recipes_have_higher_tier_inputs() {
        let higher_tier = [
            ForgedLight,
            EchoGlass,
            StillbornSong,
            PurifiedVoid,
            EmberEcho,
            CondensedEmber,
        ];
        for r in all_recipes().iter().filter(|r| r.tier == 3) {
            assert!(
                higher_tier.contains(&r.input_a) || higher_tier.contains(&r.input_b),
                "tier 3 recipe ({:?}+{:?}->{:?}) should have at least one higher-tier input",
                r.input_a,
                r.input_b,
                r.output
            );
        }
    }

    // ── recipe amounts ────────────────────────────────────────────────────────
}
