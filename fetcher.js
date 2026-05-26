
async function getPuzzle(size, index) {
    return await fetch("https://www.puzzle-nonograms.com/", {
    "headers": {
        "accept": "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7",
        "accept-language": "en-US,en;q=0.9,zh-CN;q=0.8,zh;q=0.7",
        "cache-control": "no-cache",
        "content-type": "application/x-www-form-urlencoded",
        "pragma": "no-cache",
        "priority": "u=0, i",
        "sec-ch-ua": "\"Chromium\";v=\"148\", \"Google Chrome\";v=\"148\", \"Not/A)Brand\";v=\"99\"",
        "sec-ch-ua-mobile": "?0",
        "sec-ch-ua-platform": "\"Windows\"",
        "sec-fetch-dest": "document",
        "sec-fetch-mode": "navigate",
        "sec-fetch-site": "same-origin",
        "sec-fetch-user": "?1",
        "upgrade-insecure-requests": "1"
    },
    "referrer": "https://www.puzzle-nonograms.com/specific.php",
    "body": `specific=1&size=${size / 5 - 1}&specid=${index}`,
    "method": "POST",
    "mode": "cors",
    "credentials": "include"
    }).then(res => res.text()).then(str => {
        const index = str.indexOf("var task");
        return str.substring(index + 12, str.indexOf("'", index + 12));
    }).then(str => str.replaceAll(".", " ").replaceAll("/", "\n").split("\n")).then(arr => 
        `${size}\n${arr.splice(0, size).join("\n")}\n\n${arr.join("\n")}\n`
    );
}

const fs = require("fs");
const size = 10;
const MAX_CONCURRENT = 5;
const MAX_INDEX = 100;

async function run() {
    let curr = 0;
    let promises = [];
    for (let index = 1; index <= MAX_INDEX; index++) {
        if (curr >= MAX_CONCURRENT) {
            await Promise.all(promises);
            curr = 0;
        }
        promises.push(getPuzzle(size, index).then(str => fs.writeFile(`boards/${size}x${size}/${index}.txt`, str, () => {})));
        curr++;
    }
}

run();
