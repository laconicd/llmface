async function mockFetch(url) {
  const u = new URL(url);
  const code = u.searchParams.get("mockStatus");

  console.log("url:", url, "code:", code);

  const mockResponse = {
    "id": "chatcmpl-66pazqqn38ep40xq0lvcy",
    "object": "chat.completion",
    "created": 1763446063,
    "model": "qwen3-0.6b-mlx",
    "choices": [
      {
        "index": 0,
        "message": {
          "role": "assistant",
          "content": "<think>\nOkay, the user asked \"What day is it today?\" and I need to respond in rhymes. The previous answer was \"Today is Thursday.\" So, the user now wants me to continue with the same structure.\n\nFirst, I should confirm the day again. The user's question is straightforward. Then, I need to form a rhyme that includes the day and maybe another statement about something related to it. The rhymes could be \"Today is Thursday, and the sun shines bright.\" That way, it's a direct answer.\n\nI should check if there are any other possible rhymes or if the user wants to modify it further. Since the user only asked for a rhyme, I can stick with this one. Make sure it's simple and rhymes perfectly. Alright, that should do.\n</think>\n\nToday is Thursday,  \nThe sun shines bright and fair.",
          "tool_calls": []
        },
        "logprobs": null,
        "finish_reason": "stop"
      }
    ],
    "usage": {
      "prompt_tokens": 28,
      "completion_tokens": 177,
      "total_tokens": 205
    },
    "stats": {},
    "system_fingerprint": "qwen3-0.6b-mlx"
  };

  const response = new Response(JSON.stringify(mockResponse), {
    status: code, // 성공 상태 코드    
    headers: {
      'Content-Type': 'application/json'
    }
  });

  return response;
}

export function mockFetchInit() {
  if (window.originFetch) return;
  console.log("mockFetch Init");
  window.originFetch = window.fetch;
  window.fetch = mockFetch;
}

export function mockFetchRestore() {
  if (!window.originFetch) return;
  console.log("mockFetch Restore");
  window.fetch = window.originFetch;
  delete window.originFetch;
}