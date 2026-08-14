browser.tabs.onActivated.addListener(async (activeInfo) => {
    const tab = await browser.tabs.get(activeInfo.tabId);
    const data = JSON.stringify({
        url: tab.url,
        title: tab.title,
    });

    fetch("http://127.0.0.1:3000/tab_changed", {
        method: "POST",
        headers: {
            "Content-Type": "application/json",
        },
        body: data,
    });
    console.log(data);
    console.log(tab.url, tab.title);
});

browser.tabs.onUpdated.addListener((tabId, changeInfo, tab) => {
    if (changeInfo.status === "complete") {
        const data = JSON.stringify({
            url: tab.url,
            title: tab.title,
        });
        fetch("http://127.0.0.1:3000/tab_changed", {
            method: "POST",
            headers: {
                "Content-Type": "application/json",
            },
            body: data,
        });
        console.log(tab.url, tab.title);
        console.log(data);
    }
});
