export default async function handler(req, res) {
  if (req.method !== "GET") {
    return res.status(405).json({ error: "Method not allowed" });
  }

  const headers = {
    Accept: "application/vnd.github+json",
    "User-Agent": "numpad2arrow-stats",
  };
  if (process.env.GITHUB_TOKEN) {
    headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  }

  try {
    const ghRes = await fetch(
      "https://api.github.com/repos/huyvu2512/numpad2arrow/releases?per_page=20",
      { headers }
    );
    if (!ghRes.ok) {
      return res.status(ghRes.status).json({ error: "GitHub API error" });
    }

    const list = await ghRes.json();
    const releases = Array.isArray(list) ? list.filter((r) => r && !r.draft) : [];
    const latest = releases[0];
    if (!latest) {
      return res.status(404).json({ error: "No releases found" });
    }

    let downloadUrl = null;
    let sha256 = null;
    if (Array.isArray(latest.assets)) {
      const exe =
        latest.assets.find((a) => /^Numpad2Arrow\.exe$/i.test(a.name)) ||
        latest.assets.find((a) => /\.exe$/i.test(a.name));
      if (exe && exe.browser_download_url) {
        downloadUrl = exe.browser_download_url;
      }
      if (exe && typeof exe.digest === "string" && exe.digest.startsWith("sha256:")) {
        sha256 = exe.digest.slice(7).toLowerCase();
      }
    }

    const totalDownloads = releases.reduce(
      (sum, rel) =>
        sum +
        (Array.isArray(rel.assets)
          ? rel.assets.reduce((s, a) => s + (a.download_count || 0), 0)
          : 0),
      0
    );

    res.setHeader("Cache-Control", "public, s-maxage=60, stale-while-revalidate=300");
    return res.status(200).json({
      version: latest.tag_name || latest.name || "v1.0.0",
      downloadUrl,
      sha256,
      totalDownloads,
    });
  } catch (err) {
    return res.status(500).json({ error: String(err) });
  }
}
