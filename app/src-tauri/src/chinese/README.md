# OpenCC dictionaries

VoiceKey embeds these UTF-8 dictionaries for macOS dictation output. They are exports of the dictionary files used in the [OpenCC 1.4.2](https://github.com/BYVoid/OpenCC/tree/ver.1.4.2) configurations `s2twp` (Taiwan Traditional with regional terms), `s2tw` (Taiwan Traditional character variants), and `tw2sp` (Simplified, using the default that omits rare inferred forms). The shared `TSCharacters` and `TWVariantsRev` dictionaries are also used by the text-polish output check.

To refresh these files, set `OPENCC_DATA_DIR` to an OpenCC installation's `share/opencc` directory and run the following from the repository root using that version's `opencc_dict` tool. When switching OpenCC versions, check the conversion configs for dictionary and stage changes and update the bundled notice.

```sh
for file in app/src-tauri/src/chinese/*.txt crates/core/data/opencc/*.txt; do
  name=${file##*/}
  opencc_dict -i "$OPENCC_DATA_DIR/${name%.txt}.ocd2" -o "$file" -f ocd2 -t text
done
```

See the bundled [OpenCC license](../../resources/OpenCC-LICENSE.txt).
