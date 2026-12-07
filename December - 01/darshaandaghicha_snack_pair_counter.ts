import * as readline from "node:readline/promises";
import { stdin as input, stdout as output } from "node:process";

const rl = readline.createInterface({ input, output });

const main = async (): Promise<void> => {
    try {
        const numberOfPacks: number = parseInt(await rl.question(""));
        const pointsStr = "1 2 4 5 3";
        const target: number = 6;

        let pairs: number = 0;
        const points: number[] = pointsStr
            .trim()
            .split(/\s+/)
            .map((x) => parseInt(x));
        if (!numberOfPacks || points.length !== numberOfPacks) {
            console.log("Invalid Input");
            return;
        }
        for (let i = 0; i < points.length; i++) {
            for (let j = i + 2; j < points.length; j++) {
                if (points[i] + points[j] === target) {
                    pairs += 1;
                }
            }
        }
        console.log(pairs);
    } catch (error) {
        console.log("Failed");
        return;
    } finally {
        rl.close();
    }
};

main();
