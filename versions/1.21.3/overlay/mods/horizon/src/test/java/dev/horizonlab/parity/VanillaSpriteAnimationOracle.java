package dev.horizonlab.parity;

import com.google.gson.*;
import com.mojang.blaze3d.platform.NativeImage;
import java.io.*;
import java.lang.reflect.*;
import java.nio.file.*;
import java.util.*;
import net.minecraft.client.renderer.texture.SpriteContents;
import net.minecraft.client.renderer.texture.SpriteTicker;
import net.minecraft.client.resources.metadata.animation.*;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.server.packs.resources.ResourceMetadata;
import static dev.horizonlab.parity.VanillaCuboidModelOracle.map;

/**
 * Invokes the 1.21.3 animation metadata serializer and the real sprite
 * tick state, without GPU draws.
 *
 * <p>1.21.3 parses animation metadata with the Gson
 * {@link AnimationMetadataSectionSerializer} (section name {@code "animation"});
 * the codec/record form and its {@code CODEC} field do not exist here. Frame
 * sizes come from {@link AnimationMetadataSection#calculateFrameSize}, and the
 * tick sequence from {@link SpriteContents} itself.
 *
 * <p>The ticker has no state-only tick: {@code tickAndUpload} uploads the
 * frame it lands on. Headless there is no GL context, so an upload attempt
 * throws — after the frame/subFrame advance, which precedes the upload in
 * both branches. The throw is therefore the upload decision itself
 * ({@code needs_draw}), and the fields already hold the true post-tick
 * state. A tick that uploads nothing returns normally.
 */
public final class VanillaSpriteAnimationOracle {
    private static final Gson JSON = new GsonBuilder().serializeNulls().create();
    private static Object field(Object target, String name) throws Exception {
        var field = target.getClass().getDeclaredField(name);
        field.setAccessible(true);
        return field.get(target);
    }
    private static void setInt(Object target, String name, int value) throws Exception {
        var field = target.getClass().getDeclaredField(name);
        field.setAccessible(true);
        field.setInt(target, value);
    }
    private static Object createTicker(Object animation) throws Exception {
        var method = animation.getClass().getDeclaredMethod("createTicker");
        method.setAccessible(true);
        return method.invoke(animation);
    }
    /** Runs one vanilla tick; returns whether it tried to upload a frame. */
    private static boolean tick(Object ticker) throws Exception {
        var method = ticker.getClass().getDeclaredMethod("tickAndUpload", int.class, int.class);
        method.setAccessible(true);
        try {
            method.invoke(ticker, 0, 0);
            return false;
        } catch (InvocationTargetException error) {
            return true;
        }
    }
    private static Object sample(Object ticker, List<int[]> sequence, boolean dirty, boolean needsDraw)
            throws Exception {
        int index = (int) field(ticker, "frame"), sub = (int) field(ticker, "subFrame");
        var current = sequence.get(index);
        int blend = (int) ((float) sub / (float) current[1] * 1000.0f);
        return Arrays.asList(index, sub, current[0], sequence.get((index + 1) % sequence.size())[0],
                dirty, needsDraw, blend);
    }
    private static boolean rolledToNewFrame(Object ticker, List<int[]> sequence, int preIndex)
            throws Exception {
        int frame = (int) field(ticker, "frame"), sub = (int) field(ticker, "subFrame");
        return sub == 0 && sequence.get(frame)[0] != preIndex;
    }
    private static Object probe(JsonObject row) throws Exception {
        JsonElement parsed = JsonParser.parseString(row.get("json").getAsString());
        if (!parsed.isJsonObject()) {
            return null;
        }
        AnimationMetadataSection metadata;
        try {
            metadata = AnimationMetadataSection.SERIALIZER.fromJson(parsed.getAsJsonObject());
        } catch (RuntimeException error) {
            return null;
        }
        int width = row.get("width").getAsInt(), height = row.get("height").getAsInt();
        var size = metadata.calculateFrameSize(width, height);
        var frames = new ArrayList<Object>();
        for (Object frame : (List<?>) field(metadata, "frames")) {
            int time = (int) field(frame, "time");
            frames.add(map("index", field(frame, "index"), "time", time == -1 ? null : time));
        }
        int frameWidth = (int) field(metadata, "frameWidth");
        int frameHeight = (int) field(metadata, "frameHeight");
        var result = map("metadata", map("frames", frames, "width", frameWidth == -1 ? null : frameWidth,
                "height", frameHeight == -1 ? null : frameHeight, "frametime", metadata.getDefaultFrameTime(),
                "interpolate", metadata.isInterpolatedFrames()),
                "size", new int[]{size.width(), size.height()});
        // This guard scopes allocation to valid sprite grids. Frame-size calculation
        // above remains tested for impossible dimensions; loader errors are separate.
        if (size.width() > width || size.height() > height || width % size.width() != 0
                || height % size.height() != 0) {
            return result;
        }
        var sections = new ResourceMetadata.Builder()
                .put(AnimationMetadataSection.SERIALIZER, metadata).build();
        try (var contents = new SpriteContents(ResourceLocation.parse("horizon:probe"), size,
                new NativeImage(width, height, true), sections)) {
            var animation = field(contents, "animatedTexture");
            if (animation == null) {
                result.put("animation", null);
                return result;
            }
            var sequence = new ArrayList<int[]>();
            for (Object frame : (List<?>) field(animation, "frames")) {
                sequence.add(new int[]{(int) field(frame, "index"), (int) field(frame, "time")});
            }
            var ticker = createTicker(animation);
            try {
                var samples = new ArrayList<Object>();
                // Tick 0 is the initial state, uploaded when the atlas first drew it.
                samples.add(sample(ticker, sequence, true, true));
                int ticks = row.get("ticks").getAsInt();
                for (int tick = 0; tick < ticks; tick++) {
                    int preIndex = sequence.get((int) field(ticker, "frame"))[0];
                    boolean uploaded = tick(ticker);
                    samples.add(sample(ticker, sequence,
                            rolledToNewFrame(ticker, sequence, preIndex), uploaded));
                }
                // Probe native tick transitions near very long frame durations too.
                var edges = new ArrayList<Object>();
                for (int index = 0; index < sequence.size(); index++) {
                    int duration = sequence.get(index)[1];
                    for (int sub : new int[]{0, 1, duration / 2, duration - 2, duration - 1}) {
                        if (sub < 0 || sub >= duration) {
                            continue;
                        }
                        int preIndex = sequence.get(index)[0];
                        setInt(ticker, "frame", index);
                        setInt(ticker, "subFrame", sub);
                        boolean uploaded = tick(ticker);
                        edges.add(sample(ticker, sequence,
                                rolledToNewFrame(ticker, sequence, preIndex), uploaded));
                    }
                }
                result.put("animation", map("sequence", sequence, "columns",
                        field(animation, "frameRowSize"), "samples", samples, "edges", edges));
            } finally {
                ((SpriteTicker) ticker).close();
            }
        }
        return result;
    }
    public static void main(String[] args) throws Exception {
        net.minecraft.SharedConstants.tryDetectVersion();
        try (var input = Files.newBufferedReader(Path.of(args[0]));
                var output = Files.newBufferedWriter(Path.of(args[1]))) {
            for (String line; (line = input.readLine()) != null;) {
                var row = JsonParser.parseString(line).getAsJsonObject();
                Object value;
                var probe = probe(row);
                value = probe == null ? map("name", row.get("name").getAsString(), "error", true)
                        : map("name", row.get("name").getAsString(), "value", probe);
                output.write(JSON.toJson(value));
                output.newLine();
            }
        }
    }
}
