# Troubleshooting

Common issues and solutions when using LLM Face with LMStudio.

## 🤖 LMStudio Connection Issues

### "Failed to fetch" or Network Error
This is the most common error, usually caused by CORS or the server not running.

**Solutions:**
1.  **Check Server Status**: Ensure LMStudio is running and the Local Server is started (green "Start Server" button).
2.  **Verify Port**: Default port is `1234`. If you changed it, update the extension settings.
3.  **CORS Settings**:
    *   In LMStudio Server settings, ensure **"Enable CORS (Cross-Origin Resource Sharing)"** is checked.
    *   This is critical because the extension runs in a browser environment and needs permission to access the local server.

### "Model not loaded"
The extension connects but returns an error about the model.

**Solutions:**
1.  Load a model in LMStudio *before* sending a message.
2.  Check the top bar in LMStudio to see if a model is currently loaded in memory.

---

## 🐛 Extension Issues

### Changes not reflecting in Chrome
If you rebuilt the project (`trunk build`) but don't see changes:
1.  Go to `chrome://extensions`.
2.  Find LLM Face.
3.  Click the **Refresh** (circular arrow) icon.
4.  Sometimes you may need to close and reopen the extension popup.

### Panic / Crash
If the extension shows a blank screen or crashes:
1.  Right-click the extension icon -> **Inspect popup**.
2.  Check the **Console** tab.
3.  Look for "panicked at..." messages. This indicates a Rust runtime error.
