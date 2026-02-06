use automerge::{AutomergeError, ChangeHash, ROOT, transaction::Transactable};
use samod_core::DocumentActorId;
use samod_test_harness::{Network, RunningDocIds, SamodRef};

fn put(mut samod: SamodRef<'_>, actor: DocumentActorId, val: &str) -> Vec<ChangeHash> {
    samod
        .with_document_by_actor(actor, |doc| {
            doc.transact::<_, _, AutomergeError>(|tx| {
                tx.put(ROOT, "foo", val)?;
                Ok(())
            })
            .unwrap();
            doc.get_heads()
        })
        .unwrap()
}

#[test]
fn document_persisted_only_after_storage_completes() {
    let mut network = Network::new();
    let alice = network.create_samod("alice");
    let RunningDocIds { actor_id, .. } = network.samod(&alice).create_document();
    network.run_until_quiescent();
    network.samod(&alice).pop_doc_persisted(actor_id);

    network.samod(&alice).pause_storage();
    put(network.samod(&alice), actor_id, "one");
    let new_heads = put(network.samod(&alice), actor_id, "two");
    network.run_until_quiescent();
    assert!(network.samod(&alice).pop_doc_persisted(actor_id).is_empty());

    network.samod(&alice).resume_storage();
    network.run_until_quiescent();
    let events = network.samod(&alice).pop_doc_persisted(actor_id);
    assert_eq!(events.last().unwrap().persisted_heads, new_heads);
}

#[test]
fn document_persisted_after_remote_change() {
    let mut network = Network::new();
    let alice = network.create_samod("alice");
    let bob = network.create_samod("bob");
    network.connect(alice, bob);
    let RunningDocIds { doc_id, actor_id } = network.samod(&alice).create_document();
    network.run_until_quiescent();
    let bob_actor = network.samod(&bob).find_document(&doc_id).unwrap();
    network.samod(&bob).pop_doc_persisted(bob_actor);

    let new_heads = put(network.samod(&alice), actor_id, "bar");
    network.run_until_quiescent();

    let events = network.samod(&bob).pop_doc_persisted(bob_actor);
    assert_eq!(events.last().unwrap().persisted_heads, new_heads);
}
