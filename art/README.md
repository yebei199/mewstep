# Artwork

Only artwork changes need these tools. The finished frames are attached to the
[release](https://github.com/yebei199/mewstep/releases) that first used them,
because every new pack would stay in the history of the repository forever.

## The paper kitten

Everything in [paper/](paper/) is code. No model, texture or font is involved.

| File                             | Contents                                                                                       |
| -------------------------------- | ---------------------------------------------------------------------------------------------- |
| [skeleton.ts](paper/skeleton.ts) | Names, counts and types of the joints                                                          |
| [poses.ts](paper/poses.ts)       | Sitting, slapping, hugging, juggling, sleeping, braking, and those on a line of text: joints, thickness, paws, chest |
| [run-keys.ts](paper/run-keys.ts) | Eight key poses of one gallop stride                                                           |
| [motion.ts](paper/motion.ts)     | What movements are built from: a frame, moving a paw, and the bridge between two poses         |
| [moves.ts](paper/moves.ts)       | How each movement plays                                                                        |
| [crawl.ts](paper/crawl.ts)       | The crawl: where each paw is in a round, and the joints that follow from it                    |
| [games.ts](paper/games.ts)       | What the kitten does with its ball on a line when nobody types                                 |
| [clips.ts](paper/clips.ts)       | The states, the rules that lead from one to the next, and the numbered frames                  |
| [draw.ts](paper/draw.ts)         | Joints to paper: skin, face, whiskers, cream gaps and the white border                         |
| [ball.ts](paper/ball.ts)         | The ball of yarn, the gaps between its strands and its loose end                               |
| [needle.ts](paper/needle.ts)     | The needle with its scarf, the double-pointed one and where the thread is tied                 |
| [sheet.ts](paper/sheet.ts)       | Runs in the browser: draws and trims single frames for the packer                              |
| [pack.ts](paper/pack.ts)         | Draws and trims every frame and writes `theme/kitten.json` and `theme/kitten.frames`           |
| [preview.ts](paper/preview.ts)   | Films the program for the release preview, with text from [letters.ts](paper/letters.ts)       |

The spine has five joints, the tail thirteen and each leg four and a paw.
A bridge lets the head arrive first and the tip of the tail last. The poses
were traced from the [target sheets](../docs/concept/README.md#the-paper-kitten).

The tools are TypeScript. Node.js 26 runs them as they are, and those that draw
in a browser first check and compile them into `target/art/`.
With Node.js 26, a Chromium browser and pngquant, run:

```sh
export CHROME=/usr/bin/chromium
npm ci
npm run typecheck
npm test
node art/paper/pack.ts
cargo test --locked
```

One test checks that no joint jumps where two clips meet. Rasterization
can vary slightly by browser.

Attach the new `theme/kitten.frames` to the next release, and put its address
and hash into [flake.nix](../flake.nix). `nix hash file theme/kitten.frames`
prints the hash.

Run `node art/paper/preview.ts target/release/mewstep` with FFmpeg on the
PATH to record `target/preview.webp`. Attach it to the matching GitHub release
and update the preview links in the root, docs and docs/concept READMEs.
Keep the animation out of Git just like the frame pack.

## The earlier Blender kitten

Version 0.2.0 shipped a kitten rendered from a Blender model. Its sources left
the repository on 2026-12-31. [The last commit that has them](https://github.com/yebei199/mewstep/tree/c276d659fdf9660b14cde68383861b69bbbdf4d0/art)
also has the instructions to rebuild it.
