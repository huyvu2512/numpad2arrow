export default async function handler(req, res) {
  if (req.method !== "POST") {
    return res.status(405).json({ error: "Method not allowed" });
  }

  const token = process.env.GITHUB_TOKEN;
  if (!token) {
    return res.status(500).json({ error: "Missing GITHUB_TOKEN" });
  }

  const { title, body } = req.body || {};
  const cleanTitle = String(title || "").trim().slice(0, 120);
  const cleanBody = String(body || "").trim().slice(0, 4000);

  if (!cleanTitle && !cleanBody) {
    return res.status(400).json({ error: "Empty report" });
  }

  try {
    const ghRes = await fetch(
      "https://api.github.com/repos/huyvu2512/numpad2arrow/issues",
      {
        method: "POST",
        headers: {
          Authorization: `Bearer ${token}`,
          Accept: "application/vnd.github+json",
          "User-Agent": "numpad2arrow-report",
          "Content-Type": "application/json",
        },
        body: JSON.stringify({
          title: cleanTitle || "User Feedback",
          body: cleanBody || "(No details provided)",
          labels: ["user-report"],
        }),
      }
    );

    if (!ghRes.ok) {
      const errText = await ghRes.text();
      return res.status(ghRes.status).json({ error: errText });
    }

    const issue = await ghRes.json();
    return res.status(201).json({ ok: true, url: issue.html_url });
  } catch (err) {
    return res.status(500).json({ error: String(err) });
  }
}
