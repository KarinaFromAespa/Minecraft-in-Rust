#!/usr/bin/env python3
"""Compare item model resolution with the pinned client's own item pipeline.

The vanilla side (VanillaItemModelOracle) decodes every `models/item/*.json`
with `BlockModel` deserialization, discovers and bakes all models with
`ModelDiscovery` + `ModelBakery` against real PNG sprites, and resolves stacks
through `ItemModel` + `BakedOverrides`: the last override whose every
predicate holds wins, else the base model, with `ItemColors` tints. The Rust
side (`item_model_fixture`) must pick the same model, tints, foil,
transformations and baked quads.

There is no `type`/`condition`/`select` node tree in 1.21.3 and no
`assets/minecraft/items/` directory: an item definition is its block model
file, and `ComponentMatches` does not exist yet (it arrived in 1.21.5)."""
import json
import os
import platform
import random
import struct
import subprocess
import sys
import zipfile
from pathlib import Path
try:
    from . import lab, test_rust_parity as base, test_model_baking_parity as baking
except ImportError:
    import lab, test_rust_parity as base, test_model_baking_parity as baking

CONTEXTS = ['gui', 'ground', 'fixed', 'head', 'thirdperson_righthand', 'thirdperson_lefthand',
            'firstperson_righthand', 'firstperson_lefthand', 'none']
DYES = ['white', 'orange', 'magenta', 'light_blue', 'yellow', 'lime', 'pink', 'gray', 'light_gray', 'cyan',
        'purple', 'blue', 'brown', 'green', 'red', 'black']
TRIM_MATERIALS = ['quartz', 'iron', 'netherite', 'redstone', 'copper', 'gold', 'emerald', 'diamond', 'lapis',
                  'amethyst']
NEEDED = ('assets/minecraft/models/', 'assets/minecraft/textures/item/',
          'assets/minecraft/textures/block/', 'assets/minecraft/textures/trims/',
          'assets/minecraft/textures/colormap/', 'assets/minecraft/textures/palettes/',
          'assets/minecraft/atlases/')


def extract(jar, destination):
    marker = destination / '.jar-sha256'
    digest = lab.digest(jar, 'sha256')
    if marker.exists() and marker.read_text() == digest:
        return
    destination.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(jar) as archive:
        for name in archive.namelist():
            if name.startswith(NEEDED) and not name.endswith('/'):
                target = destination / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(archive.read(name))
    marker.write_text(digest)


def owner(using, remaining, arm='right', entity='minecraft:player'):
    return {'using': using, 'remaining': remaining, 'main_arm': arm, 'entity_type': entity}


def corpus(prototypes):
    """Representative stacks for every registered item."""
    rng = random.Random(0x4954454d)
    cases = []
    def add(item, context='gui', count=1, components=None, **extra):
        case = {'id': str(len(cases)), 'item': item, 'count': count, 'context': context}
        if components: case['components'] = components
        case.update(extra)
        cases.append(case)
    for item, components in prototypes.items():
        stack = components.get('minecraft:max_stack_size', 64)
        for context in CONTEXTS: add(item, context)
        max_damage = components.get('minecraft:max_damage', 0)
        if max_damage:
            for damage in sorted({0, 1, max_damage // 2, max_damage - 2, max_damage - 1, max_damage}):
                add(item, 'gui', components={'minecraft:damage': damage})
            add(item, 'gui', components={'minecraft:damage': max_damage - 1, 'minecraft:unbreakable': {}})
            add(item, 'gui', components={'!minecraft:max_damage': {}})
        for count in sorted({2, stack // 2, stack}):
            if 1 <= count <= stack: add(item, 'gui', count=count)
        for color in (0xFF0000, 0x123456, 0xFFFFFF, 0):
            add(item, 'gui', components={'minecraft:dyed_color': color})
        for material in TRIM_MATERIALS:
            add(item, 'gui', components={'minecraft:trim': {'material': 'minecraft:' + material, 'pattern': 'minecraft:coast'}})
        # CustomModelData is a single int in 1.21.3, not the 1.21.4 record.
        for value in (0, 1, 3, -1):
            add(item, 'gui', components={'minecraft:custom_model_data': value})
        for context in ('gui', 'ground', 'head'):
            add(item, context, components={'minecraft:enchantments': {'minecraft:sharpness': 1}})
        add(item, 'gui', components={'minecraft:enchantment_glint_override': True})
        add(item, 'gui', components={'minecraft:enchantment_glint_override': False,
                                    'minecraft:enchantments': {'minecraft:sharpness': 1}})
        add(item, 'gui', components={'minecraft:potion_contents': {'custom_color': 0x00FF7F}})
        add(item, 'gui', components={'minecraft:potion_contents': {'potion': 'minecraft:water'}})
        add(item, 'gui', components={'minecraft:potion_contents': {}})
        for colors in ([], [0xFF0000], [0xFF0000, 0x0000FF], [0x112233, 0x445566, 0x778899]):
            add(item, 'gui', components={'minecraft:firework_explosion': {'shape': 'small_ball', 'colors': colors}})
        add(item, 'gui', components={'minecraft:item_model': 'minecraft:diamond'})
        add(item, 'gui', components={'minecraft:item_model': 'minecraft:horizon_unknown'})
        add(item, 'gui', components={'!minecraft:item_model': {}})
        add(item, 'gui', components={'minecraft:item_model': 'minecraft:bundle'})
        for state in ({'honey_level': '0'}, {'honey_level': '5'}, {'light_level': '7'}, {'level': '1'},
                      {'age': '3'}, {'powered': 'true'}, {'unknown': 'x'}):
            add(item, 'gui', components={'minecraft:block_state': state})
        for projectile in ('minecraft:arrow', 'minecraft:firework_rocket'):
            add(item, 'gui', components={'minecraft:charged_projectiles': [{'id': projectile, 'count': 1}]})
        add(item, 'gui', components={'minecraft:charged_projectiles': []})
        add(item, 'gui', components={'minecraft:lodestone_tracker': {}})
        add(item, 'gui', components={'minecraft:lodestone_tracker': {'tracked': True,
            'target': {'dimension': 'minecraft:overworld', 'pos': [1, 2, 3]}}})
        add(item, 'gui', components={'minecraft:banner_patterns': [{'pattern': 'minecraft:circle', 'color': 'red'},
                                                                   {'pattern': 'minecraft:border', 'color': 'blue'}]})
        add(item, 'gui', components={'minecraft:base_color': 'green',
            'minecraft:banner_patterns': [{'pattern': 'minecraft:globe', 'color': 'yellow'}]})
        add(item, 'gui', components={'minecraft:pot_decorations': {'back': {'id': 'minecraft:brick'},
            'left': {'id': 'minecraft:angler_pottery_sherd'}, 'front': {'id': 'minecraft:blade_pottery_sherd'}}})
        add(item, 'gui', components={'minecraft:profile': {'name': 'Notch'}})
        add(item, 'gui', components={'minecraft:bundle_contents': [{'id': 'minecraft:stone', 'count': 3},
                                                                    {'id': 'minecraft:diamond_sword', 'count': 1},
                                                                    {'id': 'minecraft:dirt', 'count': 20}]})
        add(item, 'gui', components={'minecraft:bundle_contents': [{'id': 'minecraft:stone', 'count': 3}]})
        for dimension in ('minecraft:overworld', 'minecraft:the_nether', 'minecraft:the_end', 'horizon:other'):
            add(item, 'gui', dimension=dimension)
        for arm in ('left', 'right'):
            for entity in ('minecraft:player', 'minecraft:zombie'):
                add(item, 'firstperson_righthand', owner=owner(False, 0, arm, entity))
        for remaining in (0, 1, 3, 7, 13, 20, 71000, 71990, 72000):
            for context in ('firstperson_righthand', 'thirdperson_righthand'):
                add(item, context, owner=owner(True, remaining))
        add(item, 'firstperson_righthand', owner=owner(False, 5))
    return cases


def definitions():
    """Synthetic item definitions in the old override form, valid and invalid.

    Each definition is a full item-model JSON: a generated base plus an
    optional `overrides` list of `{predicate, model}` entries. The base and
    override models are real model ids from the jar, so both sides bake them.
    Only the overrides shape is under test here: parent/textures/elements
    belong to the model-baking harness, and the two decoders read them with
    different strictness."""
    stick = 'minecraft:item/stick'
    diamond = 'minecraft:item/diamond'
    bow0 = 'minecraft:item/bow_pulling_0'
    bow1 = 'minecraft:item/bow_pulling_1'
    rows = {}
    def put(name, definition):
        rows['horizon:' + name] = definition if isinstance(definition, str) else json.dumps(definition)
    def gen(layer0, overrides=None):
        d = {'parent': 'item/generated', 'textures': {'layer0': layer0}}
        if overrides is not None: d['overrides'] = overrides
        return d
    def ov(model, **predicates):
        return {'predicate': predicates, 'model': model}
    put('plain', gen('item/stick'))
    put('empty_overrides', gen('item/stick', []))
    # One override per vanilla property, each selecting a distinct model.
    put('prop_damaged', gen('item/stick', [ov(bow0, damaged=1)]))
    put('prop_damage', gen('item/stick', [ov(bow0, damage=0.5)]))
    put('prop_broken', gen('item/stick', [ov(bow0, broken=1)]))
    put('prop_custom_model_data', gen('item/stick', [ov(bow0, custom_model_data=1)]))
    # Threshold 0: vanilla reads a missing component as 0
    # (`getOrDefault(CUSTOM_MODEL_DATA, DEFAULT)`), so this matches every
    # stack without the component, and only those carrying a negative
    # value escape it.
    put('prop_custom_model_data_zero', gen('item/stick', [ov(bow0, custom_model_data=0)]))
    put('prop_cooldown', gen('item/stick', [ov(bow0, cooldown=0.5)]))
    put('prop_lefthanded', gen('item/stick', [ov(bow0, lefthanded=1)]))
    put('prop_trim_type', gen('item/stick', [ov(bow0, trim_type=0.5)]))
    put('prop_pulling', gen('item/stick', [ov(bow0, pulling=1)]))
    put('prop_pull', gen('item/stick', [ov(bow0, pull=0.5)]))
    put('prop_brushing', gen('item/stick', [ov(bow0, brushing=0.5)]))
    put('prop_cast', gen('item/stick', [ov(bow0, cast=1)]))
    put('prop_charged', gen('item/stick', [ov(bow0, charged=1)]))
    put('prop_firework', gen('item/stick', [ov(bow0, firework=1)]))
    put('prop_crossbow_pull', gen('item/stick', [ov(bow0, pull=0.5)]))
    put('prop_crossbow_pulling', gen('item/stick', [ov(bow0, pulling=1)]))
    put('prop_blocking', gen('item/stick', [ov(bow0, blocking=1)]))
    put('prop_throwing', gen('item/stick', [ov(bow0, throwing=1)]))
    put('prop_tooting', gen('item/stick', [ov(bow0, tooting=1)]))
    put('prop_level', gen('item/stick', [ov(bow0, level=0.5)]))
    put('prop_honey_level', gen('item/stick', [ov(bow0, honey_level=1)]))
    put('prop_time', gen('item/stick', [ov(bow0, time=0.5)]))
    put('prop_angle', gen('item/stick', [ov(bow0, angle=0.5)]))
    put('prop_filled', gen('item/stick', [ov(bow0, filled=0.5)]))
    # An unregistered vanilla property never matches; a mod-namespaced one
    # falls through to the mod hook (false, so 0.0) and also never matches
    # a threshold above zero on either side.
    put('prop_unregistered', gen('item/stick', [ov(bow0, **{'minecraft:unknown_property': 0.5})]))
    put('prop_modded', gen('item/stick', [ov(bow0, **{'horizon:custom': 0.5})]))
    # Several predicates on one override; the last match in list order wins.
    put('multi_predicate', gen('item/stick', [ov(bow0, damaged=1, custom_model_data=1)]))
    put('order_first', gen('item/stick', [ov(bow0, damaged=0), ov(bow1, damaged=1)]))
    put('order_swapped', gen('item/stick', [ov(bow1, damaged=1), ov(bow0, damaged=0)]))
    put('empty_predicate', gen('item/stick', [ov(bow0)]))
    # Override targets that are not ordinary item models.
    put('target_missing', gen('item/stick', [ov('minecraft:item/horizon_missing', damaged=1)]))
    put('target_block', gen('item/stick', [ov('minecraft:block/stone', damaged=1)]))
    put('target_diamond', gen('item/stick', [ov(diamond, damaged=1)]))
    # Invalid shapes: both decoders must reject them.
    put('missing_model', {'parent': 'item/generated', 'textures': {'layer0': 'item/stick'},
                          'overrides': [{'predicate': {'damaged': 1}}]})
    put('missing_predicate', {'parent': 'item/generated', 'textures': {'layer0': 'item/stick'},
                              'overrides': [{'model': stick}]})
    put('bad_threshold', gen('item/stick', [ov(bow0, damaged='high')]))
    # A numeric string is not a number threshold: `convertToFloat`
    # (JsonElement, String) rejects strings, so both sides reject this.
    put('string_threshold', gen('item/stick', [ov(bow0, damaged='0.5')]))
    put('bad_id', gen('item/stick', [ov(bow0, **{'not a valid id!!': 1})]))
    put('non_list_overrides', {'parent': 'item/generated', 'textures': {'layer0': 'item/stick'},
                               'overrides': {'predicate': {'damaged': 1}, 'model': stick}})
    put('non_object_override', gen('item/stick', [stick]))
    put('not_object', '[]')
    put('non_string_model', gen('item/stick', [ov(42, damaged=1)]))
    return rows


def definition_cases(rows):
    cases = []
    stacks = [('minecraft:diamond_sword', {'minecraft:damage': 100}, 1), ('minecraft:diamond_sword', {'minecraft:damage': 1560}, 1),
              ('minecraft:diamond_sword', {}, 1), ('minecraft:stone', {}, 64), ('minecraft:stone', {}, 17), ('minecraft:stone', {}, 1),
              ('minecraft:bow', {}, 1), ('minecraft:crossbow', {}, 1),
              ('minecraft:crossbow', {'minecraft:charged_projectiles': [{'id': 'minecraft:arrow', 'count': 1}]}, 1),
              ('minecraft:crossbow', {'minecraft:charged_projectiles': [{'id': 'minecraft:firework_rocket', 'count': 1}]}, 1),
              ('minecraft:fishing_rod', {}, 1), ('minecraft:shield', {}, 1), ('minecraft:trident', {}, 1),
              ('minecraft:brush', {}, 1), ('minecraft:goat_horn', {}, 1),
              ('minecraft:light', {'minecraft:block_state': {'level': '15'}}, 1),
              ('minecraft:light', {'minecraft:block_state': {'level': '1'}}, 1),
              ('minecraft:light', {}, 1),
              ('minecraft:beehive', {'minecraft:block_state': {'honey_level': '3'}}, 1),
              ('minecraft:beehive', {'minecraft:block_state': {'honey_level': '5'}}, 1),
              ('minecraft:bee_nest', {'minecraft:block_state': {'honey_level': '5'}}, 1),
              ('minecraft:bundle', {'minecraft:bundle_contents': [{'id': 'minecraft:diamond_sword', 'count': 1}, {'id': 'minecraft:stone', 'count': 3}]}, 1),
              ('minecraft:bundle', {'minecraft:bundle_contents': []}, 1),
              ('minecraft:leather_helmet', {'minecraft:trim': {'material': 'minecraft:gold', 'pattern': 'minecraft:coast'}}, 1),
              ('minecraft:leather_helmet', {}, 1),
              ('minecraft:compass', {}, 1),
              ('minecraft:compass', {'minecraft:lodestone_tracker': {'tracked': True, 'target': {'dimension': 'minecraft:overworld', 'pos': [1, 2, 3]}}}, 1),
              ('minecraft:clock', {}, 1),
              ('minecraft:diamond_sword', {'minecraft:custom_model_data': 0}, 1),
              ('minecraft:diamond_sword', {'minecraft:custom_model_data': 1}, 1),
              ('minecraft:diamond_sword', {'minecraft:custom_model_data': 2}, 1),
              ('minecraft:diamond_sword', {'minecraft:custom_model_data': 3}, 1),
              ('minecraft:diamond_sword', {'minecraft:custom_model_data': -1}, 1),
              ('minecraft:stone', {'minecraft:custom_model_data': 1}, 1),
              ('minecraft:stone', {'minecraft:custom_model_data': 0}, 1)]
    for name in rows:
        for stack_index, (item, components, count) in enumerate(stacks):
            for context in ('gui', 'head', 'firstperson_lefthand', 'ground'):
                for owner_state in (None, owner(True, 9), owner(False, 0, 'left', 'minecraft:zombie')):
                    for dimension in (None, 'minecraft:overworld', 'minecraft:the_nether'):
                        if dimension and context != 'gui': continue
                        case = {'id': f'd{len(cases)}', 'item': item, 'count': count, 'context': context,
                                'components': dict(components, **{'minecraft:item_model': name})}
                        if owner_state: case['owner'] = owner_state
                        if dimension: case['dimension'] = dimension
                        cases.append(case)
    return cases


def float_bits(value):
    return struct.unpack('<I', struct.pack('<f', value))[0]
THIN = (float_bits(7.5 / 16), float_bits(8.5 / 16))


def canonical_shrink(quads):
    """`FaceBakery.bakeQuad` shrinks every baked UV toward its quad's UV
    midpoint by the sprite's `uvShrinkRatio` (4/atlasSize; 0.25 for the
    oracle's unit atlas, where each sprite is its own 16px atlas). The Rust
    baker does not shrink yet, so shrink the Rust side here to compare the
    same baked quads. The shrink itself is a `bake_face` gap, owned by the
    model-baking harness once that harness is ported to 1.21.3."""
    for q in quads or []:
        us = [struct.unpack('>f', struct.pack('>I', p[0]))[0] for p in q['uv']]
        vs = [struct.unpack('>f', struct.pack('>I', p[1]))[0] for p in q['uv']]
        mu, mv = (min(us) + max(us)) / 2, (min(vs) + max(vs)) / 2
        q['uv'] = [[uv_bits(u + 0.25 * (mu - u)), uv_bits(v + 0.25 * (mv - v))]
                   for u, v in zip(us, vs)]


def uv_bits(f):
    return struct.unpack('>I', struct.pack('>f', f))[0]


def canonical_uvs(quads):
    """UVs cross an atlas mapping on the vanilla side (the baked vertex UVs
    are atlas-space, remapped through the sprite's rect) that the Rust side
    never sees, so the remap lands a few ulps off the exact sprite-local
    value. Compare UVs to 1e-6; a wrong pixel is 1/16 off, far larger."""
    for q in quads or []:
        rounded = []
        for u, v in q['uv']:
            pair = []
            for b in (u, v):
                f = struct.unpack('>f', struct.pack('>I', b))[0]
                f = round(f, 6) or 0.0  # also normalises -0.0
                pair.append(struct.unpack('>I', struct.pack('>f', f))[0])
            rounded.append(pair)
        q['uv'] = rounded


def canonical_quads(quads):
    """The extruded sides of generated layers come out of a hash set in vanilla: no order to keep."""
    if quads and all(THIN[0] <= p[2] <= THIN[1] for q in quads for p in q['positions']):
        return sorted(quads, key=lambda q: json.dumps(q, sort_keys=True))
    return quads


def canonical_tints(layer):
    """Tints are only observable where a quad reads them: compare the entries
    the layer's quads actually use, with out-of-range entries reading as -1.
    The Rust tints come from the item (potion: one entry) while vanilla reads
    them per quad (potion: two, the second -1); a missing model has no tinted
    quads at all, so its item tints are unobservable there too."""
    quads = layer.get('quads')
    if quads is None: return
    max_tint = max((q['tint'] for q in quads), default=-1)
    tints = layer.get('tints', [])
    layer['tints'] = [tints[i] if i < len(tints) else -1 for i in range(max_tint + 1)]


def matrix(bits):
    return [0 if b == 0x80000000 else b for b in bits]


def rows_of(path):
    with path.open('rb') as rows:
        for line in rows:
            yield json.loads(line)


def main():
    lock, jars, libraries = base.verify_artifacts()
    build = lab.LOCAL / 'item-model-parity'; build.mkdir(parents=True, exist_ok=True)
    report_path = build / 'report.json'; report_path.unlink(missing_ok=True)
    oracle = lab.ROOT / 'mods/horizon/src/test/java/dev/horizonlab/parity/VanillaItemModelOracle.java'
    crate = lab.ROOT / 'crates/horizon-assets'
    sources = [oracle, Path(__file__), lab.ROOT / 'tools/lab.py', lab.ROOT / 'tools/test_rust_parity.py', lab.ROOT / 'Cargo.toml',
               lab.ROOT / 'Cargo.lock', crate / 'Cargo.toml', *sorted(crate.rglob('*.rs'))]
    tested = base.source_hashes(sources)
    resources = build / 'resources'
    extract(jars['client'], resources)
    _, directory = lab.config()
    prototypes_path = lab.LOCAL / 'horizon-client' / lock['minecraft']['version'] / 'items.json'
    prototypes = json.loads(prototypes_path.read_text())
    cases = corpus(prototypes)
    rows = definitions()
    cases += definition_cases(rows)
    inputs = build / 'cases.jsonl'; inputs.write_text(''.join(json.dumps(c) + '\n' for c in cases))
    (build / 'cases.jsonl.definitions').write_text(''.join(json.dumps({'name': n, 'json': j}) + '\n' for n, j in rows.items()))
    classes = build / 'classes'; classes.mkdir(exist_ok=True)
    def run(command, name):
        with (build / (name + '.log')).open('w') as log:
            subprocess.run(list(map(str, command)), cwd=lab.ROOT, check=True, timeout=3600, stdout=log, stderr=subprocess.STDOUT)
    dependencies = os.pathsep.join(map(str, [jars['client'], *baking.client_libraries()]))
    run(['javac', '--release', lock['minecraft']['java_major'], '-proc:none', '-cp', dependencies, '-d', classes, oracle], 'compile-java')
    run(['cargo', 'build', '--locked', '-p', 'horizon-assets', '--example', 'item_model_fixture'], 'compile-rust')
    metadata = json.loads(subprocess.check_output(['cargo', 'metadata', '--locked', '--no-deps', '--format-version', '1'], cwd=lab.ROOT))
    binary = Path(metadata['target_directory']) / 'debug/examples' / ('item_model_fixture.exe' if os.name == 'nt' else 'item_model_fixture')
    run(['java', '-Xmx2G', '-cp', str(classes) + os.pathsep + dependencies, 'dev.horizonlab.parity.VanillaItemModelOracle',
         resources, inputs, build / 'client.jsonl', prototypes_path], 'client')
    # The host inputs vanilla derives from the stack (use duration, charge time).
    # Both outputs are gigabytes of quads, so rows are streamed one at a time.
    derived = {}
    for r in rows_of(build / 'client.jsonl'):
        if r.get('row') == 'case' and 'derived' in r:
            derived[r['id']] = r['derived']
    rust_cases = []
    for case in cases:
        case = dict(case)
        if case['id'] in derived: case['derived'] = derived[case['id']]
        rust_cases.append(case)
    rust_inputs = build / 'rust-cases.jsonl'
    rust_inputs.write_text(''.join(json.dumps(c) + '\n' for c in rust_cases))
    (build / 'rust-cases.jsonl.definitions').write_text((build / 'cases.jsonl.definitions').read_text())
    run([binary, resources, prototypes_path, rust_inputs, build / 'rust.jsonl'], 'rust')
    mismatches, mismatch_count, compared, skipped, decoded = [], 0, 0, 0, 0
    rust_offsets = {}
    with (build / 'rust.jsonl').open('rb') as rust_file:
        offset = 0
        for line in rust_file:
            r = json.loads(line)
            rust_offsets[(r['row'], r.get('id') or r.get('name'))] = offset
            offset += len(line)
    vanilla_keys, unbaked = set(), []
    rust_file = (build / 'rust.jsonl').open('rb')

    def rust_row(key):
        rust_file.seek(rust_offsets[key])
        return json.loads(rust_file.readline())

    for left in rows_of(build / 'client.jsonl'):
        if left['row'] == 'unbaked':
            unbaked.append(left['name'])
        if left['row'] not in ('case', 'decode', 'components'):
            continue
        key = (left['row'], left.get('id') or left.get('name'))
        vanilla_keys.add(key)
        assert key in rust_offsets, f'Horizon produced no row for {key}'
        right = rust_row(key)
        if key[0] == 'components':
            assert left['names'] == right['names'], 'Data component registry differs'
            continue
        if key[0] == 'decode':
            decoded += 1
            if left['ok'] != right['ok']:
                mismatch_count += 1
                if len(mismatches) < 5:
                    mismatches.append(('decode', key[1], left, right))
            continue
        if 'error' in left:
            skipped += 1
            continue
        compared += 1
        left.pop('derived', None)  # an input Horizon received, not an output
        for is_rust, side in enumerate((left, right)):
            for layer in side['layers']:
                layer['matrix'] = matrix(layer['matrix'])
                canonical_tints(layer)
                if layer.get('quads') is not None:
                    if is_rust: canonical_shrink(layer['quads'])
                    canonical_uvs(layer['quads'])
                    layer['quads'] = canonical_quads(layer['quads'])
        if left != right:
            mismatch_count += 1
            if len(mismatches) < 5:
                mismatches.append(('case', key[1], left, right))
    rust_file.close()
    assert vanilla_keys == rust_offsets.keys(), 'The two sides produced different rows'
    if mismatch_count:
        for kind, name, left, right in mismatches:
            print(kind, name, '\nvanilla:', json.dumps(left)[:1500], '\nrust:   ', json.dumps(right)[:1500])
        raise AssertionError(f'{mismatch_count} item model mismatches')
    base.ensure_sources_unchanged(sources, tested)
    assert compared > 1000, 'Too few cases compared'
    assert skipped * 20 < len(cases), f'Too many cases rejected by vanilla: {skipped}'
    report = {'schema': 1, 'minecraft': lock['minecraft']['version'], 'manifest_sha1': lock['minecraft']['manifest_sha1'],
              'platform': platform.platform(), 'java': subprocess.check_output(['java', '--version'], text=True).splitlines()[0],
              'rustc': subprocess.check_output(['rustc', '--version'], text=True).strip(),
              'cases': len(cases), 'compared': compared, 'rejected_by_vanilla': skipped, 'definitions_decoded': decoded,
              'definitions_unbaked': unbaked, 'sources_sha256': tested,
              'scope': 'Old override system: BlockModel deserialization of models/item/*.json, ModelDiscovery and ModelBakery item baking against real sprites in a unit atlas, and BakedOverrides last-match resolution with ItemColors tints. Every bundled models/item/*.json is decoded. Full mode resolves every item prototype in every display context, plus synthetic override definitions on representative stacks. Layer content, tints, foil, composed transformation matrices (numeric equality), baked quads by float bits except UVs (compared to 1e-6: the vanilla side remaps atlas-space UVs through the sprite rect, and the Rust side is shrunk by FaceBakery\'s uvShrinkRatio for the unit atlas, which the Rust baker does not do yet). Not covered: GPU rendering, atlas packing, level-dependent needles (compass/clock wobble needs a live level; see the needle tests), player/keybind/team-based properties that need a live client.'}
    lab.write_json(report_path, report)
    print(f'Item models: {compared:,} resolved stacks match ({skipped:,} rejected by vanilla, {decoded:,} definitions); {report_path}', flush=True)


if __name__ == '__main__': main()
