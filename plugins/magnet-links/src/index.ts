function linkifyMagnets(msg: Phoenix.Message) {
  if (typeof msg.content !== "string" || msg.content.length === 0) return
  if (!msg.content.includes("magnet:?")) return

  msg.content = msg.content.replaceAll(/(?<=^|\s)magnet:\?\S+/gm, (magnet) => {
    let dn = /magnet:.*?[?&]dn=([^&]*)/.exec(magnet)?.[1] ?? 'magnet'
    try {
      dn = decodeURIComponent(dn.replace(/\+/g, " ")).replaceAll("\`", "\\'")
    } catch { // URIError
      dn = "magnet"
    }
    return `[\`${dn}\`](<https://lifailon.github.io/magnet2url#${magnet}>)`
  });
}

phoenix.discord.onResponse({ method: "GET", pathPrefix: "/channels/", pathSuffix: "/messages" }, (res) => {
  if (res.status !== 200) return
  if (!/^\/channels\/\d+\/messages(?:\?|$)/.test(res.path)) return
  if (!res.body.includes("magnet:?")) return // minor optimization: dont parse json for batch that contains nothing to fix

  const messages = JSON.parse(res.body) as unknown
  if (!Array.isArray(messages)) return
  if (messages.some(message => Object.hasOwn(message, "content")))

  messages.map(linkifyMagnets)
  return { body: messages }
})
phoenix.hook(phoenix.gateway.messageCreate, { before: linkifyMagnets })
phoenix.hook(phoenix.gateway.messageUpdate, { before: linkifyMagnets })
