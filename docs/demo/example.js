'use strict';

(() => {
  const params = new URLSearchParams(location.search);
  if (params.has('step') || params.has('branch')) {
    location.replace('album.html' + location.search + location.hash);
    return;
  }

  const $ = selector => document.querySelector(selector);
  const text = {
    en: {
      demo: 'Interactive example · Preset replies', star: 'Star on GitHub',
      title: 'The book swap moved. ', question: 'Does Lin know?', alone: 'Who needs to know?',
      lead: 'You pasted a notice. You never asked AgentYou to write a message.',
      you: 'What you shared', change: 'Change your original plan',
      ride: 'Lin picks me up', solo: 'I bike there alone', notice: 'Then you pasted the organizer’s notice',
      agent: 'What AgentYou did', unsent: 'Unsent draft · Edit here',
      copy: 'Copy draft', copied: 'Copied. Nothing was sent.', manual: 'Select the draft and copy it manually.',
      yourTurn: 'You decide whether to send it.',
      handled: 'Mark handled', restore: 'Restore draft',
      closed: 'You marked this as handled. The draft is put away. No message was sent.',
      whyQuiet: 'You’ve seen the new time and nobody is coming to pick you up. There’s no ride to reschedule.',
      quiet: 'No draft. No message.', back: 'What if Lin offered a ride?',
      scope: 'This example uses preset replies. The app can’t see your group chat. You paste the notice, then Jev and a language model consider it alongside earlier notes. Results can differ.',
      try: 'Run the app', album: 'Another example · A family album', feedback: 'Share a fictional example on GitHub'
    },
    zh: {
      demo: '互动示例 · 回答已预设', star: 'GitHub Star',
      title: '换书会改期了，', question: '小林知道吗？', alone: '还要告诉谁？',
      lead: '你只贴了主办方的通知，没让知微帮你写消息。',
      you: '你记下的两件事', change: '你原本打算怎么去？',
      ride: '小林来接我', solo: '我自己骑车去', notice: '后来，你贴了一条通知',
      agent: '知微做了什么', unsent: '给小林的草稿 · 可以修改，尚未发送',
      copy: '复制草稿', copied: '已复制，没有发送给任何人。', manual: '已选中草稿，请手动复制。',
      yourTurn: '你看完再决定发不发。',
      handled: '标为已处理', restore: '恢复草稿',
      closed: '你已处理好这件事，知微收起了草稿，没有替你发消息。',
      whyQuiet: '你已经看过通知，自己骑车去也不用跟谁重新约时间。',
      quiet: '知微没有写草稿，也没再提醒你。', back: '换成小林来接我',
      scope: '示例里的回答事先写好了。实际使用时，知微不会读取你的群聊。你贴入通知、连接模型并允许外部调用后，Jev 和语言模型才会结合之前的约定来判断，结果可能不同。',
      try: '在本机试试', album: '另一个例子 · 给老照片写说明', feedback: '分享你想到的场景'
    }
  };
  const zh = params.get('lang') === 'zh' || (!params.has('lang') && navigator.language.startsWith('zh'));
  const lang = zh ? 'zh' : 'en';
  const words = text[lang], plans = window.agentYouPlans[lang];
  const draft = $('#draft');
  document.documentElement.lang = zh ? 'zh-CN' : 'en';
  $('nav').ariaLabel = zh ? '主导航' : 'Main';
  $('#language').textContent = zh ? 'English' : '中文';
  $('#language').lang = zh ? 'en' : 'zh-CN';
  $('.brand').href = './index.html?lang=' + lang;
  $('#album').href = 'album.html?lang=' + lang;
  if (zh) $('#try').href = 'https://github.com/Oklahomawhore/AgentYou/blob/master/README.zh-CN.md#上手试试';
  document.querySelectorAll('[data-label]').forEach(el => el.textContent = words[el.dataset.label]);
  $('#update').textContent = plans.update;
  draft.value = plans.draft;
  const ride = $('[value="ride"]'), solo = $('[value="solo"]');
  let handled = false;
  if (params.get('plan') === 'solo') solo.checked = true;

  function fitDraft() {
    draft.style.height = 'auto';
    draft.style.height = draft.scrollHeight + 2 + 'px';
    $('#copy').disabled = !draft.value.trim();
    $('#status').textContent = words.yourTurn;
  }
  function render() {
    const alone = solo.checked;
    const title = $('#title');
    title.replaceChildren(words.title, document.createElement('em'));
    title.lastChild.textContent = alone ? words.alone : words.question;
    document.title = 'AgentYou · ' + title.textContent;
    $('#plan').textContent = alone ? plans.solo : plans.ride;
    $('#why').textContent = alone ? words.whyQuiet : handled ? words.closed : plans.reason;
    $('#reply').hidden = alone || handled;
    $('#closed').hidden = alone || !handled;
    $('#quiet').hidden = !alone;
    if (!alone && !handled) fitDraft();
    const q = '?lang=' + lang + (alone ? '&plan=solo' : '');
    if (location.protocol !== 'file:' && location.search !== q) history.replaceState(null, '', q + location.hash);
  }
  $('#language').onclick = () => {
    location.search = 'lang=' + (zh ? 'en' : 'zh') + (solo.checked ? '&plan=solo' : '');
  };
  $('fieldset').onchange = render;
  $('#back').onclick = () => { ride.checked = true; render(); ride.focus(); };
  $('#handled').onclick = () => { handled = true; render(); $('#restore').focus(); };
  $('#restore').onclick = () => { handled = false; render(); $('#handled').focus(); };
  draft.oninput = fitDraft;
  window.addEventListener('resize', () => { if (!$('#reply').hidden) fitDraft(); });
  $('#copy').onclick = async () => {
    try {
      await navigator.clipboard.writeText(draft.value);
      $('#status').textContent = words.copied;
    } catch {
      draft.focus();
      draft.select();
      $('#status').textContent = words.manual;
    }
  };
  $('.spread').hidden = false;
  render();
})();
