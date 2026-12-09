# Setting up the AI (free first)

ChartLens tries providers in order, top to bottom in **Settings**, and uses the first one that answers with a readable result. Each report says which provider produced it.

## 1. RTX 5090 desktop (main engine)

1. Install **Ollama** 0.12.7 or later from ollama.com.
2. In a terminal: `ollama pull qwen3-vl:32b-instruct` (about 21 GB).
3. In ChartLens **Settings**, pick the preset **RTX 5090 desktop (32 GB) — largest model**, press **Test**, then **Save settings**.

To let your other computers use this desktop, make Ollama listen on your home network:

- Windows: Start menu → "Edit environment variables for your account" → add `OLLAMA_HOST` = `0.0.0.0`, then quit and restart Ollama from the tray.
- Allow Ollama through Windows Defender Firewall for **Private** networks when asked (port 11434).
- Find the desktop's address: `ipconfig` → IPv4 address, e.g. `192.168.1.20`.

Only do this on a trusted home network; anyone on it could use the model.

## 2. RTX 4080 laptop (12 GB) and Mac mini M4 (16 GB)

Run a smaller model locally: `ollama pull qwen3-vl:8b-instruct`, then choose the preset **12–16 GB GPU or Mac mini M4**. Or use the desktop over the network (next section) when you're home; it reads charts better.

## 3. Laptops without a graphics card

In **Settings**, type the desktop's address in "Desktop name or IP", choose **Use my desktop over the home network**, press **Test**. If the desktop is asleep, ChartLens moves on to Gemini within about 3 seconds.

## 4. Gemini free tier (backup)

1. Get a free key at aistudio.google.com → **Get API key**.
2. Paste it in **Settings → Gemini (free tier) → API key → Save key**.

On the free tier Google may use what you send to improve its products. If that matters for a chart (for example, one showing your account), switch on **Local only**.

## 5. Claude (paid, last resort, off by default)

Enable **Claude (paid)**, paste an Anthropic API key, and either set a daily limit above $0 or leave it at $0 and approve single calls when ChartLens asks. The per-million-token prices in Settings are used to estimate and record cost; check them against Anthropic's current pricing.

## LM Studio instead of Ollama

Load a Qwen3-VL model in LM Studio, start its local server, and choose the **LM Studio on this computer** preset. Set the model field to the model name LM Studio shows.
