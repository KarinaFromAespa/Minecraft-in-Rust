package dev.horizonlab.parity;

import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import com.mojang.serialization.JsonOps;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import net.minecraft.client.renderer.block.model.BakedQuad;
import net.minecraft.client.renderer.block.model.BakedOverrides;
import net.minecraft.client.renderer.block.model.ItemOverride;
import net.minecraft.client.renderer.block.model.ItemTransforms;
import net.minecraft.client.renderer.texture.TextureAtlasSprite;
import net.minecraft.client.resources.model.BakedModel;
import net.minecraft.client.resources.model.ModelBaker;
import net.minecraft.core.Direction;
import net.minecraft.core.component.DataComponents;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.TagParser;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.RandomSource;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.block.state.BlockState;

/**
 * Actual component codec and {@code BakedOverrides} selection, without graphics.
 *
 * <p>1.21.3's {@code CustomModelData} is a single int, and the model it selects comes from the
 * item's overrides: the first override whose every predicate holds (the evaluated property is at
 * least the threshold). The baker hands back a marker model per id so the selected id can be read
 * back from the real {@code findOverride}.
 */
public final class VanillaStackModelFlagsOracle {
    /** A baked model that only remembers which id it was baked from. */
    private static final class MarkerBakedModel implements BakedModel {
        private final ResourceLocation id;

        MarkerBakedModel(ResourceLocation id) {
            this.id = id;
        }

        @Override
        public List<BakedQuad> getQuads(BlockState state, Direction face, RandomSource random) {
            return List.of();
        }

        @Override
        public boolean useAmbientOcclusion() {
            return false;
        }

        @Override
        public boolean isGui3d() {
            return false;
        }

        @Override
        public boolean usesBlockLight() {
            return false;
        }

        @Override
        public boolean isCustomRenderer() {
            return false;
        }

        @Override
        public TextureAtlasSprite getParticleIcon() {
            return null;
        }

        @Override
        public ItemTransforms getTransforms() {
            return null;
        }
    }

    public static void main(String[] args) throws Exception {
        ParityData.init();
        ModelBaker baker = (id, state) -> new MarkerBakedModel(id);
        var overrides =
                new BakedOverrides(
                        baker,
                        List.of(
                                new ItemOverride(
                                        ResourceLocation.parse("horizon:item/three"),
                                        List.of(
                                                new ItemOverride.Predicate(
                                                        ResourceLocation.parse(
                                                                "minecraft:custom_model_data"),
                                                        3.0f))),
                                new ItemOverride(
                                        ResourceLocation.parse("horizon:item/one"),
                                        List.of(
                                                new ItemOverride.Predicate(
                                                        ResourceLocation.parse(
                                                                "minecraft:custom_model_data"),
                                                        1.0f)))));
        try (var out = Files.newBufferedWriter(Path.of(args[1]), StandardCharsets.UTF_8)) {
            for (var line : Files.readAllLines(Path.of(args[0]), StandardCharsets.UTF_8)) {
                var input = JsonParser.parseString(line).getAsJsonObject();
                var codec = DataComponents.CUSTOM_MODEL_DATA.codec();
                var tag = TagParser.parseTag(input.get("nbt").getAsString());
                var data = codec.parse(NbtOps.INSTANCE, tag).getOrThrow();
                var stack = new ItemStack(Items.DIAMOND);
                stack.set(DataComponents.CUSTOM_MODEL_DATA, data);
                var found = overrides.findOverride(stack, null, null, 0);
                var result = new JsonObject();
                result.add("id", input.get("id"));
                result.add("component", codec.encodeStart(JsonOps.INSTANCE, data).getOrThrow());
                result.addProperty(
                        "selected",
                        found == null
                                ? "minecraft:item/diamond"
                                : ((MarkerBakedModel) found).id.toString());
                out.write(result.toString());
                out.newLine();
            }
        }
    }
}
