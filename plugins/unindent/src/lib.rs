use std::{
   borrow::Cow,
   cell::RefCell,
};

use exports::sunbird::plugin::{
   messages_handler::Verdict as SendVerdict,
   rewrite_handler::Verdict as RewriteVerdict,
};
use sunbird::plugin::{
   discord::{
      self,
      Method,
      Request,
      Response,
      Route,
   },
   discord_write,
   entities::{
      Body,
      Message,
   },
   gateway::{
      self,
      Filter,
      Payload,
   },
   messages,
   regex::{
      Pattern,
      PatternFlags,
   },
   rewrite,
   types::Place,
};
use sunbird_sdk::{
   Api,
   Event,
};

struct State {
   fence:     Pattern,
   _create:   gateway::Subscription,
   _update:   gateway::Subscription,
   _messages: discord::Interceptor,
   _send:     messages::SendHook,
}

thread_local! {
   static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

struct UnindentCode;

#[sunbird_sdk::plugin(
   grants: [rewrite, discord_write, messages],
   description: "Removes shared leading indentation from fenced code blocks",
   version: "1.0.0",
   author: "luci.78",
)]
impl Plugin for UnindentCode {
   async fn init() -> Result<(), String> {
      let fence = Pattern::parse("```.*?```", PatternFlags::GLOBAL | PatternFlags::DOT_ALL)?;
      let empty = Filter {
         channel: None,
         guild:   None,
         author:  None,
      };
      STATE.set(Some(State {
         fence,
         _create: rewrite::intercept(0, Event::MessageCreate.name(), empty)?,
         _update: rewrite::intercept(0, Event::MessageUpdate.name(), empty)?,
         _messages: discord_write::intercept_responses(0, &Route {
            method:   Some(Method::Get),
            endpoint: Api::Messages.into(),
         }),
         _send: messages::hook_send(0),
      }));
      Ok(())
   }

   fn rewrite(_tag: u32, payload: &Payload) -> RewriteVerdict {
      if let Some(message) = payload.message() {
         unindent_message(&message);
      }
      RewriteVerdict::Keep
   }

   async fn discord_rewrite_response(
      _tag: u32,
      _request: Request,
      status: u16,
      body: &Body,
   ) -> Option<Response> {
      if status != 200 {
         return None;
      }
      body.messages().iter().for_each(unindent_message);
      None
   }

   fn send(_tag: u32, text: String, _place: Place) -> SendVerdict {
      unindent(&text).map_or(SendVerdict::Keep, SendVerdict::Replace)
   }
}

fn unindent_message(message: &Message) {
   if let Some(next) = message.content().as_deref().and_then(unindent) {
      let _ = message.set_content(&next);
   }
}

fn unindent(text: &str) -> Option<String> {
   if !text.contains("```") {
      return None;
   }
   STATE.with_borrow(|state| {
      let matches = state.as_ref()?.fence.find(text);
      if matches.is_empty() {
         return None;
      }

      let mut out = String::with_capacity(text.len());
      let mut cursor = 0;
      for found in matches {
         let (start, end) = (found.whole.start as usize, found.whole.end as usize);
         out.push_str(&text[cursor..start]);
         out.push_str(&unindent_fence(&text[start..end]));
         cursor = end;
      }
      out.push_str(&text[cursor..]);
      (out != text).then_some(out)
   })
}

fn unindent_fence(block: &str) -> Cow<'_, str> {
   let Some((header, rest)) = block.split_once('\n') else {
      return Cow::Borrowed(block);
   };
   let (body, closing) = match rest.rsplit_once('\n') {
      Some((body, last)) if last.trim_start_matches([' ', '\t']) == "```" => (body, "\n```"),
      _ => (rest, ""),
   };
   Cow::Owned(format!("{header}\n{}{closing}", unindent_block(body)))
}

fn unindent_block(s: &str) -> String {
   let lines: Vec<String> = s
      .split('\n')
      .map(|line| {
         let ws = line.bytes().take_while(|b| matches!(b, b' ' | b'\t')).count();
         format!("{}{}", line[..ws].replace('\t', "  "), &line[ws..])
      })
      .collect();

   let Some(min_indent) = lines
      .iter()
      .filter_map(|line| {
         let rest = line.trim_start_matches(' ');
         (!rest.trim_start().is_empty()).then_some(line.len() - rest.len())
      })
      .min()
      .filter(|&n| n > 0)
   else {
      return s.to_owned();
   };

   let prefix = " ".repeat(min_indent);
   lines
      .iter()
      .map(|line| line.strip_prefix(&prefix).unwrap_or(line))
      .collect::<Vec<_>>()
      .join("\n")
}
