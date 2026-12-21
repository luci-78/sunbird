function unindentBlock(str: string): string {
  str = str.replace(/^[ \t]+/gm, s => s.replace(/\t/g, "  "))
  const minIndent = str.match(/^ *(?=\S)/gm)
    ?.reduce((prev, curr) => Math.min(prev, curr.length), Infinity) ?? 0
  if (minIndent === 0) return str
  return str.replace(new RegExp(`^ {${minIndent}}`, "gm"), "")
}

function unindentText(text: string): string {
  return text.replaceAll(/```.*?```/gs, m => {
    const lines = m.split("\n")
    if (lines.length < 3) return m
    const suffix = lines.at(-1)!.startsWith("```") ? `\n${lines.pop()}` : "";
    return `${lines[0]}\n${unindentBlock(lines.slice(1).join("\n"))}${suffix}`
  })
}

function unindentMessage(msg: Phoenix.Message) {
  if (typeof msg.content !== "string") return
  if (!msg.content.includes("```")) return
  msg.content = unindentText(msg.content)
}

phoenix.discord.onResponse({ method: "GET", pathPrefix: "/channels/", pathSuffix: "/messages" }, (res) => {
  if (res.status !== 200) return
  if (!/^\/channels\/\d+\/messages(?:\?|$)/.test(res.path)) return
  if (!res.body.includes("```")) return

  const messages = res.json()
  if (!Array.isArray(messages)) return
  for (const message of messages) {
    if (message && typeof message === "object" && Object.hasOwn(message, "content"))
      unindentMessage(message)
  }
  return { body: messages }
})
phoenix.hook(phoenix.gateway.messageCreate, { before: unindentMessage })
phoenix.hook(phoenix.gateway.messageUpdate, { before: unindentMessage })
phoenix.messages.onSend(text => {
  if (!text.includes("```")) return
  const newText = unindentText(text)
  if (newText !== text) return newText
})
