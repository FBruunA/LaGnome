// Initial messages wait for the private port delivered by the Activity to this origin.
if (!window.ipc) {
  const backlog = [];
  let endpoint;
  window.ipc = {postMessage: value => endpoint ? endpoint.postMessage(value) : backlog.push(value)};
  window.addEventListener('message', event => {
    if(endpoint || event.data !== 'LaGnome' || !event.ports[0]) return;
    endpoint = event.ports[0];
    endpoint.onmessage = event => window.receive(JSON.parse(event.data));
    for (const value of backlog.splice(0)) endpoint.postMessage(value);
  });
}
