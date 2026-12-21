use plugin_harness::{
   Event,
   Message,
   scenario,
};

scenario!(removes_shared_indentation_from_a_fenced_block, |app| {
   let message = Message::new(900).saying("```rust\n    fn main() {\n        println!(\"hi\");\n    }\n```");

   let shown = app
      .receive(Event::MessageCreate, &message)
      .expect("Discord takes the message");

   assert_eq!(
      shown.content(),
      "```rust\nfn main() {\n    println!(\"hi\");\n}\n```"
   );
});

scenario!(leaves_a_block_with_no_shared_indentation_unchanged, |app| {
   let message = Message::new(900).saying("```make\nall:\n\t@echo ok\n```");

   let shown = app
      .receive(Event::MessageCreate, &message)
      .expect("Discord takes the message");

   assert_eq!(shown.content(), "```make\nall:\n\t@echo ok\n```");
});

scenario!(trims_indentation_from_text_you_send, |app| {
   assert_eq!(
      app.send("```python\n    def f():\n        return 1\n```").as_deref(),
      Some("```python\ndef f():\n    return 1\n```")
   );
});

scenario!(leaves_text_without_fences_unchanged, |app| {
   assert_eq!(app.send("just some text").as_deref(), Some("just some text"));
});
