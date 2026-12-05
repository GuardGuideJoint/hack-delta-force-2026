"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Extraction Radar': 'Preset Extraction Radar on the Delta Force page.',
    'ESP': 'ESP for Delta Force.',
    'No Recoil': 'No Recoil for Delta Force.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# page-hq2j-06e961
