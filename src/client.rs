use std::error::Error;

use proto::notes_client::NotesClient;
use proto::{CreateNoteRequest, GetNoteRequest, ListNotesRequest, UpdateNoteRequest};

mod proto {
    tonic::include_proto!("notes");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut client = NotesClient::connect("http://[::1]:50051").await?;

    let create_response = tonic::Request::new(CreateNoteRequest {
        title: "Rust client note".to_string(),
        content: "This note was created by the Rust client".to_string(),
    });

    let create_response = client.create_note(create_response).await?;
    println!("Created note: {:?}", create_response.get_ref());

    let note_id = create_response
        .get_ref()
        .note
        .as_ref()
        .expect("server returned no note")
        .id 
        .clone();

    let get_request = tonic::Request::new(GetNoteRequest {
        id: note_id.clone(),
    });

    let get_response = client.get_note(get_request).await?;
    println!("Got note: {:?}", get_response.get_ref());

    let update_request = tonic::Request::new(UpdateNoteRequest {
        id: note_id,
        title: "Updated Rust client note".to_string(),
        content: "This note was updated by the Rust client".to_string(),
    });


    let update_response = client.update_note(update_request).await?;
    println!("Updated note: {:?}", update_response.get_ref());

    let list_request = tonic::Request::new(ListNotesRequest {});

    let list_response = client.list_notes(list_request).await?;
    println!("List of notes: {:?}", list_response.get_ref());

    Ok(())
}