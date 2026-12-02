package dev.horizonlab.parity;

import com.google.gson.*;
import com.mojang.blaze3d.platform.NativeImage;
import com.mojang.serialization.JsonOps;
import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.CompletableFuture;
import java.util.stream.*;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.block.model.BakedQuad;
import net.minecraft.client.renderer.block.model.BlockModel;
import net.minecraft.client.renderer.block.model.ItemOverride;
import net.minecraft.client.renderer.block.model.ItemTransform;
import net.minecraft.client.renderer.block.model.ItemTransforms;
import net.minecraft.client.renderer.texture.*;
import net.minecraft.client.resources.metadata.animation.AnimationMetadataSection;
import net.minecraft.client.resources.model.*;
import net.minecraft.core.HolderLookup;
import net.minecraft.core.RegistryAccess;
import net.minecraft.core.component.DataComponentType;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.resources.RegistryOps;
import com.google.gson.JsonParser;
import net.minecraft.util.RandomSource;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.decoration.ArmorStand;
import net.minecraft.world.item.*;
import net.minecraft.world.level.GrassColor;
import net.minecraft.world.level.Level;
import org.joml.Matrix4f;
import org.joml.Quaternionf;
import org.joml.Vector3fc;

/**
 * Drives the pinned 1.21.3 client's own item pipeline headlessly: the item JSONs
 * ({@code models/item/*.json}) decoded by {@code BlockModel} deserialization,
 * {@code ModelDiscovery} + {@code ModelBakery} against real PNG sprites, and
 * {@code ItemModelShaper} semantics ({@code ItemModel} + {@code BakedOverrides})
 * with {@code ItemColors} tints. Sprites are real PNGs in a unit atlas; the
 * player skin cache and GPU are never touched.
 *
 * <p>There is no {@code ItemStackRenderState} in 1.21.3: the layer is the one
 * model {@code ItemRenderer.resolveModelOverride} picks (the first override
 * whose predicates hold, else the base), with its own quads, display
 * transform, particle sprite and block-light flag.
 */
public final class VanillaItemModelOracle {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static long bits(float value) { return Integer.toUnsignedLong(Float.floatToIntBits(value)); }
    static Map<String, Object> map(Object... values) {
        var result = new TreeMap<String, Object>();
        for (int i = 0; i < values.length; i += 2) result.put((String) values[i], values[i + 1]);
        return result;
    }

    static Path root;
    static HolderLookup.Provider registries;
    static RegistryOps<JsonElement> ops;
    static final ResourceLocation BLOCKS = TextureAtlas.LOCATION_BLOCKS;
    // 1.21.3 has no TextureAtlas.LOCATION_ITEMS: the items atlas id is a literal.
    static final ResourceLocation ITEMS = ResourceLocation.withDefaultNamespace("textures/atlas/items.png");

    static final class Sprite extends TextureAtlasSprite {
        Sprite(ResourceLocation atlas, SpriteContents contents) { super(atlas, contents, contents.width(), contents.height(), 0, 0); }
    }

    /** Sprites loaded on demand from the extracted jar. */
    static final class Regions extends HashMap<ResourceLocation, TextureAtlasSprite> {
        final boolean items;
        Regions(boolean items) { this.items = items; }
        @Override public TextureAtlasSprite get(Object key) {
            var id = (ResourceLocation) key;
            boolean itemAtlas = id.getPath().startsWith("item/") || id.getPath().startsWith("trims/");
            if (itemAtlas != items) return null;
            return computeIfAbsent(id, k -> load(k, items ? ITEMS : BLOCKS));
        }
    }
    static TextureAtlasSprite load(ResourceLocation id, ResourceLocation atlas) {
        try {
            var png = root.resolve("assets").resolve(id.getNamespace()).resolve("textures").resolve(id.getPath() + ".png");
            if (!Files.isRegularFile(png)) {
                // Armour trim textures come from the atlas's paletted_permutations source.
                var generated = generatedSprites(atlas).get(id);
                return generated == null ? null : new Sprite(atlas, generated.apply(null));
            }
            NativeImage image;
            try (var in = Files.newInputStream(png)) { image = NativeImage.read(in); }
            var size = new net.minecraft.client.resources.metadata.animation.FrameSize(image.getWidth(), image.getHeight());
            var mcmeta = png.resolveSibling(png.getFileName() + ".mcmeta");
            if (Files.isRegularFile(mcmeta)) {
                var json = JsonParser.parseString(Files.readString(mcmeta)).getAsJsonObject();
                if (json.has("animation")) {
                    var animation = AnimationMetadataSection.SERIALIZER.fromJson(json.getAsJsonObject("animation"));
                    size = animation.calculateFrameSize(image.getWidth(), image.getHeight());
                }
            }
            return new Sprite(atlas, new SpriteContents(id, size, image, net.minecraft.server.packs.resources.ResourceMetadata.EMPTY));
        } catch (IOException e) { throw new UncheckedIOException(e); }
    }

    static final Map<ResourceLocation, Map<ResourceLocation, net.minecraft.client.renderer.texture.atlas.SpriteSource.SpriteSupplier>> GENERATED = new HashMap<>();
    /** The atlas's paletted_permutations sprites, run by vanilla's own source over the extracted resources. */
    static Map<ResourceLocation, net.minecraft.client.renderer.texture.atlas.SpriteSource.SpriteSupplier> generatedSprites(ResourceLocation atlas) {
        return GENERATED.computeIfAbsent(atlas, a -> {
            Map<ResourceLocation, net.minecraft.client.renderer.texture.atlas.SpriteSource.SpriteSupplier> out = new HashMap<>();
            var file = "/assets/" + a.getNamespace() + "/atlases/" + a.getPath().replaceFirst("^textures/atlas/", "").replaceFirst("\\.png$", "") + ".json";
            try (var in = VanillaItemModelOracle.class.getResourceAsStream(file)) {
                if (in == null) return out;
                var json = JsonParser.parseString(new String(in.readAllBytes(), java.nio.charset.StandardCharsets.UTF_8));
                var sources = net.minecraft.client.renderer.texture.atlas.SpriteSources.FILE_CODEC.parse(JsonOps.INSTANCE, json).getOrThrow();
                var output = new net.minecraft.client.renderer.texture.atlas.SpriteSource.Output() {
                    @Override public void add(ResourceLocation id, net.minecraft.client.renderer.texture.atlas.SpriteSource.SpriteSupplier sprite) { out.put(id, sprite); }
                    @Override public void removeAll(java.util.function.Predicate<ResourceLocation> predicate) { out.keySet().removeIf(predicate); }
                };
                for (var source : sources)
                    if (source instanceof net.minecraft.client.renderer.texture.atlas.sources.PalettedPermutations) source.run(FILES, output);
            } catch (IOException e) { throw new UncheckedIOException(e); }
            return out;
        });
    }
    /** The extracted resources as a single-pack resource manager. */
    static final net.minecraft.server.packs.resources.ResourceManager FILES = new net.minecraft.server.packs.resources.ResourceManager() {
        Path path(ResourceLocation id) { return root.resolve("assets").resolve(id.getNamespace()).resolve(id.getPath()); }
        @Override public Optional<net.minecraft.server.packs.resources.Resource> getResource(ResourceLocation id) {
            var file = path(id);
            return Files.isRegularFile(file) ? Optional.of(new net.minecraft.server.packs.resources.Resource(null, () -> Files.newInputStream(file))) : Optional.empty();
        }
        @Override public java.util.Set<String> getNamespaces() { return java.util.Set.of("minecraft"); }
        @Override public List<net.minecraft.server.packs.resources.Resource> getResourceStack(ResourceLocation id) { return getResource(id).stream().toList(); }
        @Override public Map<ResourceLocation, net.minecraft.server.packs.resources.Resource> listResources(String directory, java.util.function.Predicate<ResourceLocation> selector) { throw new UnsupportedOperationException(); }
        @Override public Map<ResourceLocation, List<net.minecraft.server.packs.resources.Resource>> listResourceStacks(String directory, java.util.function.Predicate<ResourceLocation> selector) { throw new UnsupportedOperationException(); }
        @Override public java.util.stream.Stream<net.minecraft.server.packs.PackResources> listPacks() { return java.util.stream.Stream.empty(); }
    };

    // --- Scripted owner ---
    static final class Actor extends ArmorStand {
        boolean using; int remaining; ItemStack stack = ItemStack.EMPTY; HumanoidArm arm = HumanoidArm.RIGHT;
        Actor() { super(null, null); }
        @Override public boolean isUsingItem() { return using; }
        @Override public ItemStack getUseItem() { return using ? stack : ItemStack.EMPTY; }
        @Override public int getUseItemRemainingTicks() { return remaining; }
        @Override public HumanoidArm getMainArm() { return arm; }
    }
    static Object unsafe; static Method allocate;
    @SuppressWarnings("unchecked") static <T> T make(Class<T> type) throws Exception { return (T) allocate.invoke(unsafe, type); }

    static Object field(Object target, Class<?> type, String name) throws Exception {
        var f = type.getDeclaredField(name); f.setAccessible(true); return f.get(target);
    }
    /** One baked quad, decoded from the block vertex format (8 ints: xyz, colour, uv, light). */
    static Object quad(BakedQuad q) {
        var positions = new long[4][3]; var uvs = new long[4][2];
        var vertices = q.getVertices();
        // The baked vertex UVs are in atlas space; the Rust side stores
        // them sprite-local (0..1), so remap through the sprite's rect.
        // The remap is a float round-trip of the atlas mapping, so the
        // driver compares UVs to 1e-6 rather than bit-exact.
        var sprite = q.getSprite();
        double u0 = sprite.getU0(), u1 = sprite.getU1(), v0 = sprite.getV0(), v1 = sprite.getV1();
        for (int i = 0; i < 4; i++) {
            for (int c = 0; c < 3; c++) positions[i][c] = Integer.toUnsignedLong(vertices[i * 8 + c]);
            for (int c = 0; c < 2; c++) uvs[i][c] = Integer.toUnsignedLong(vertices[i * 8 + 4 + c]);
            uvs[i][0] = bits((float) ((Float.intBitsToFloat((int) uvs[i][0]) - u0) / (u1 - u0)));
            uvs[i][1] = bits((float) ((Float.intBitsToFloat((int) uvs[i][1]) - v0) / (v1 - v0)));
        }
        return map("positions", positions, "uv", uvs, "facing", q.getDirection().getName(), "tint", q.getTintIndex(),
            "sprite", q.getSprite().contents().name().toString(),
            // `BlockElement.shade` (default true) reaches the baked quad as
            // its `shade` flag; 1.21.3 has no `shade_direction_override`
            // element field, so the bool is the whole shade contract here.
            "shade", q.isShade(), "light", q.getLightEmission());
    }
    static Object matrix(Matrix4f m) {
        var rows = new long[16];
        for (int r = 0; r < 4; r++) for (int c = 0; c < 4; c++) rows[r * 4 + c] = bits(m.getRowColumn(r, c));
        return rows;
    }
    /** {@code ItemTransform.apply} on an identity pose, then the -0.5 centring. */
    static Matrix4f transformMatrix(ItemTransform transform, boolean leftHand) {
        var pose = new Matrix4f();
        if (transform == null || transform == ItemTransform.NO_TRANSFORM) return pose.translate(-0.5f, -0.5f, -0.5f);
        float tx = leftHand ? -transform.translation.x() : transform.translation.x();
        float ry = leftHand ? -transform.rotation.y() : transform.rotation.y();
        float rz = leftHand ? -transform.rotation.z() : transform.rotation.z();
        pose.translate(tx, transform.translation.y(), transform.translation.z());
        pose.mul(new Matrix4f().rotation(new Quaternionf().rotationXYZ(
                (float) Math.toRadians(transform.rotation.x()), (float) Math.toRadians(ry), (float) Math.toRadians(rz))));
        pose.scale(transform.scale.x(), transform.scale.y(), transform.scale.z());
        pose.translate(-0.5f, -0.5f, -0.5f);
        return pose;
    }

    static Map<String, JsonObject> prototypes = new HashMap<>();

    public static void main(String[] args) throws Exception {
        net.minecraft.SharedConstants.tryDetectVersion();
        net.minecraft.server.Bootstrap.bootStrap();
        // Item tags (compasses get the special foil) come from the vanilla data pack.
        var repo = net.minecraft.server.packs.repository.ServerPacksSource.createVanillaTrustedRepository();
        repo.reload();
        repo.setSelected(List.of("vanilla"));
        try (var data = new net.minecraft.server.packs.resources.MultiPackResourceManager(net.minecraft.server.packs.PackType.SERVER_DATA, repo.openAllSelected())) {
            var layers = net.minecraft.server.RegistryLayer.createRegistryAccess();
            net.minecraft.tags.TagLoader.loadTagsForExistingRegistries(data, layers.getLayer(net.minecraft.server.RegistryLayer.STATIC))
                .forEach(net.minecraft.core.Registry.PendingTags::apply);
        }
        net.minecraft.client.renderer.texture.atlas.SpriteSources.class.getName(); // static init registers the source types
        var u = Class.forName("sun.misc.Unsafe");
        var uf = u.getDeclaredField("theUnsafe"); uf.setAccessible(true); unsafe = uf.get(null);
        allocate = u.getMethod("allocateInstance", Class.class);
        root = Path.of(args[0]);
        registries = VanillaRegistries.createLookup();
        ops = RegistryOps.create(JsonOps.INSTANCE, registries);
        // 1.21.3 items carry their default components in the Item ctor
        // (buildAndValidateComponents, including the item_model default), so
        // no binding from the prepared export is needed; args[3] is accepted
        // for the harness contract and ignored here.

        // Grass colour map for the grass tint.
        try (var in = Files.newInputStream(root.resolve("assets/minecraft/textures/colormap/grass.png")); var image = NativeImage.read(in)) {
            GrassColor.init(image.getPixels());
        }

        // Every model file, as vanilla's BlockModel deserialization reads it.
        var models = new HashMap<ResourceLocation, UnbakedModel>();
        var parsedOk = new HashMap<ResourceLocation, Boolean>();
        try (Stream<Path> files = Files.walk(root.resolve("assets/minecraft/models"))) {
            for (var file : (Iterable<Path>) files.filter(p -> p.toString().endsWith(".json"))::iterator) {
                var relative = root.resolve("assets/minecraft/models").relativize(file).toString().replace('\\', '/');
                var id = ResourceLocation.withDefaultNamespace(relative.substring(0, relative.length() - 5));
                try (var reader = Files.newBufferedReader(file)) {
                    models.put(id, BlockModel.fromStream(reader));
                    parsedOk.put(id, true);
                } catch (RuntimeException ignored) {
                    parsedOk.put(id, false);
                }
            }
        }
        var missingModel = MissingBlockModel.missingModel();
        var output = Files.newBufferedWriter(Path.of(args[2]));
        output.write(JSON.toJson(map("row", "components", "names",
            BuiltInRegistries.DATA_COMPONENT_TYPE.keySet().stream().map(ResourceLocation::toString).sorted().toList()))); output.newLine();
        // Every item definition: its file is its block model.
        var definitions = new TreeSet<ResourceLocation>();
        try (Stream<Path> files = Files.list(root.resolve("assets/minecraft/models/item"))) {
            for (var file : (Iterable<Path>) files.sorted()::iterator) {
                var name = file.getFileName().toString();
                var id = ResourceLocation.withDefaultNamespace(name.substring(0, name.length() - 5));
                definitions.add(id);
                boolean ok = parsedOk.getOrDefault(ResourceLocation.parse("minecraft:item/" + id.getPath()), false);
                output.write(JSON.toJson(map("row", "decode", "name", name, "ok", ok))); output.newLine();
            }
        }
        // Synthetic definitions from the harness: their JSON is their block model file.
        var synthetic = new HashMap<ResourceLocation, ResourceLocation>();
        try (var lines = Files.lines(Path.of(args[1] + ".definitions"))) {
            for (var line : (Iterable<String>) lines::iterator) {
                var row = JsonParser.parseString(line).getAsJsonObject();
                var id = ResourceLocation.parse(row.get("name").getAsString());
                var modelId = ResourceLocation.parse(id.getNamespace() + ":item/" + id.getPath());
                boolean ok;
                try {
                    models.put(modelId, BlockModel.fromStream(new StringReader(row.get("json").getAsString())));
                    ok = true;
                } catch (RuntimeException e) {
                    ok = false;
                }
                definitions.add(id);
                synthetic.put(id, modelId);
                output.write(JSON.toJson(map("row", "decode", "name", row.get("name").getAsString(), "ok", ok))); output.newLine();
            }
        }

        var discovery = new ModelDiscovery(models, missingModel);
        discovery.registerStandardModels(new BlockStateModelLoader.LoadedModels(Map.of()));
        // Synthetic ids are not registered items, so vanilla's mandatory set
        // never covers them: register their top models the same way it would.
        var register = ModelDiscovery.class.getDeclaredMethod("registerTopModel", ModelResourceLocation.class, UnbakedModel.class);
        register.setAccessible(true);
        for (var id : synthetic.keySet())
            register.invoke(discovery, ModelResourceLocation.inventory(id), new ItemModel(synthetic.get(id)));
        discovery.discoverDependencies();
        var blockAtlas = new Regions(false);
        var itemAtlas = new Regions(true);
        var missingSprite = new Sprite(BLOCKS, MissingTextureAtlasSprite.create());
        java.util.function.Function<Material, TextureAtlasSprite> spriteFor = material -> {
            var sprite = itemAtlas.get(material.texture());
            if (sprite == null) sprite = blockAtlas.get(material.texture());
            return sprite == null ? missingSprite : sprite;
        };
        var bakery = new ModelBakery(discovery.getTopModels(), discovery.getReferencedModels(), missingModel);
        bakery.bakeModels((location, material) -> spriteFor.apply(material));
        var baked = bakery.getBakedTopLevelModels();
        // BlockModel.bake never calls back into the ModelBaker, so a dummy
        // baker is enough for the missing model.
        var missingBaked = missingModel.bake((id, state) -> null, spriteFor, BlockModelRotation.X0_Y0);
        var itemColors = net.minecraft.client.color.item.ItemColors.createDefault(net.minecraft.client.color.block.BlockColors.createDefault());
        for (var id : definitions) if (!baked.containsKey(ModelResourceLocation.inventory(id))) {
            output.write(JSON.toJson(map("row", "unbaked", "name", id.toString()))); output.newLine();
        }

        try (var lines = Files.lines(Path.of(args[1]))) {
            for (var line : (Iterable<String>) lines::iterator) {
                var row = JsonParser.parseString(line).getAsJsonObject();
                var result = new TreeMap<String, Object>();
                result.put("row", "case"); result.put("id", row.get("id").getAsString());
                try {
                    var stackJson = new JsonObject();
                    stackJson.addProperty("id", row.get("item").getAsString());
                    stackJson.addProperty("count", row.get("count").getAsInt());
                    if (row.has("components")) stackJson.add("components", row.get("components"));
                    var stack = ItemStack.CODEC.parse(ops, stackJson).getOrThrow();
                    var context = ItemDisplayContext.CODEC.parse(JsonOps.INSTANCE, row.get("context")).getOrThrow();
                    Actor actor = null;
                    if (row.has("owner") && !row.get("owner").isJsonNull()) {
                        var o = row.getAsJsonObject("owner");
                        actor = make(Actor.class);
                        actor.using = o.get("using").getAsBoolean();
                        actor.remaining = o.get("remaining").getAsInt();
                        actor.stack = stack;
                        actor.arm = o.get("main_arm").getAsString().equals("left") ? HumanoidArm.LEFT : HumanoidArm.RIGHT;
                        var derived = new TreeMap<String, Object>();
                        derived.put("use_duration", stack.getUseDuration(actor));
                        try { derived.put("charge_duration", CrossbowItem.getChargeDuration(stack, actor)); } catch (RuntimeException e) { derived.put("charge_duration", 0); }
                        result.put("derived", derived);
                    }
                    Level level = null;
                    if (row.has("dimension") && !row.get("dimension").isJsonNull()) {
                        var dim = net.minecraft.resources.ResourceKey.create(net.minecraft.core.registries.Registries.DIMENSION, ResourceLocation.parse(row.get("dimension").getAsString()));
                        var clientLevel = make(ClientLevel.class);
                        var f = Level.class.getDeclaredField("dimension"); f.setAccessible(true);
                        var offset = (long) u.getMethod("objectFieldOffset", Field.class).invoke(unsafe, f);
                        u.getMethod("putObject", Object.class, long.class, Object.class).invoke(unsafe, clientLevel, offset, dim);
                        level = clientLevel;
                    }
                    // ItemRenderer.resolveModelOverride: the first override whose
                    // predicates hold, else the base model.
                    ResourceLocation modelId = stack.get(DataComponents.ITEM_MODEL);
                    var layers = new ArrayList<Object>();
                    if (modelId != null) {
                        var base = baked.getOrDefault(ModelResourceLocation.inventory(modelId), missingBaked);
                        ClientLevel clientLevel = level instanceof ClientLevel c ? c : null;
                        var found = base.overrides().findOverride(stack, clientLevel, actor, row.has("seed") ? row.get("seed").getAsInt() : 0);
                        var model = found != null ? found : base;
                        var quads = model.getQuads(null, null, RandomSource.create(0));
                        var maxTint = quads.stream().mapToInt(BakedQuad::getTintIndex).max().orElse(-1);
                        var tints = new int[Math.max(0, maxTint + 1)];
                        for (int i = 0; i < tints.length; i++) tints[i] = itemColors.getColor(stack, i);
                        var transforms = model.getTransforms();
                        var transform = transforms.getTransform(context);
                        var layer = new TreeMap<String, Object>();
                        layer.put("kind", "model");
                        layer.put("tints", tints);
                        layer.put("foil", !stack.hasFoil() ? "none"
                                : (stack.is(net.minecraft.tags.ItemTags.COMPASSES) || stack.is(Items.CLOCK)) ? "special" : "standard");
                        layer.put("matrix", matrix(transformMatrix(transform, context == ItemDisplayContext.THIRD_PERSON_LEFT_HAND || context == ItemDisplayContext.FIRST_PERSON_LEFT_HAND)));
                        layer.put("uses_block_light", model.usesBlockLight());
                        layer.put("particle", model.getParticleIcon().contents().name().toString());
                        layer.put("has_transform", transforms.hasTransform(context));
                        layer.put("quads", quads.stream().map(VanillaItemModelOracle::quad).toList());
                        layers.add(layer);
                    }
                    result.put("layers", layers);
                    // 1.21.3 has no oversized_in_gui, hand_animation_on_swap or
                    // swap_animation_scale in the JSON: always false, true, 1.0.
                    result.put("oversized", false);
                    result.put("swap", map("play", true, "scale", bits(1.0f)));
                } catch (Throwable e) {
                    Throwable cause = e; while (cause.getCause() != null) cause = cause.getCause();
                    result.put("error", cause.toString());
                }
                output.write(JSON.toJson(result)); output.newLine();
            }
        }
        output.close();
    }
}
