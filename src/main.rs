use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;
use tonic::transport::Server;
use tonic::{Request, Response, Status};

mod proto {
    tonic::include_proto!("notes");
}

use proto::notes_server::{Notes, NotesServer};
use proto::{
    CreateNoteRequest,
    CreateNoteResponse,
    GetNoteRequest,
    GetNoteResponse,
    ListNotesRequest,
    ListNotesResponse,
    Note,
    DeleteNoteRequest,
    DeleteNoteResponse,
    UpdateNoteRequest,
    UpdateNoteResponse,
};

#[derive(Debug, Default)]
struct AppState {
    notes: HashMap<String, Note>,
    next_id: u64,
}

type SharedState = Arc<RwLock<AppState>>;

#[derive(Debug, Clone)]
struct NotesSevice {
    state: SharedState,
}

#[tonic::async_trait]
impl Notes for NotesSevice {
    async fn create_note(
        &self,
        request: Request<CreateNoteRequest>,
    ) -> Result<Response<CreateNoteResponse>, Status> {
        let request = request.into_inner();

        if request.title.is_empty() {
            return Err(Status::invalid_argument("title can not be empty"));
        }

        if request.content.is_empty() {
            return Err(Status::invalid_argument("content can not be empty"));
        }

        let mut state = self.state.write().await;
        state.next_id += 1;

        let note = Note {
            id: state.next_id.to_string(),
            title: request.title,
            content: request.content,
        };

        state.notes.insert(note.id.clone(), note.clone());

        let response = CreateNoteResponse {
            note: Some(note),
        };

        Ok(Response::new(response))
    }

    async fn get_note(
        &self,
        request: Request<GetNoteRequest>,
    ) -> Result<Response<GetNoteResponse>, Status> {
        let request = request.into_inner();

        let state = self.state.read().await;

        let note = state
            .notes
            .get(&request.id)
            .cloned()
            .ok_or_else(|| Status::not_found("note not found"))?;

        let response = GetNoteResponse { note: Some(note) };

        Ok(Response::new(response))
    }

    async fn list_notes(
        &self,
        _request: Request<ListNotesRequest>,
    ) -> Result<Response<ListNotesResponse>, Status> {
        let state = self.state.read().await;

        let notes = state.notes.values().cloned().collect();

        let response = ListNotesResponse { notes };

        Ok(Response::new(response))
    }

    async fn delete_note(
        &self,
        request: Request<DeleteNoteRequest>,
    ) -> Result<Response<DeleteNoteResponse>, Status> {
        let request = request.into_inner();

        let mut state = self.state.write().await;

        let note = state
            .notes
            .remove(&request.id)
            .ok_or_else(|| Status::not_found("note not found"))?;

        let response = DeleteNoteResponse { note: Some(note) };

        Ok(Response::new(response))
    }

    async fn update_note(
        &self,
        request: Request<UpdateNoteRequest>,
    ) -> Result<Response<UpdateNoteResponse>, Status> {
        let request = request.into_inner();

        if request.title.is_empty() {
            return Err(Status::invalid_argument("title can not be empty"));
        }

        if request.content.is_empty() {
            return Err(Status::invalid_argument("content can not be empty"));
        }

        let mut state = self.state.write().await;

        let note = state
            .notes
            .get_mut(&request.id)
            .ok_or_else(|| Status::not_found("note not found"))?;

        note.title = request.title;
        note.content = request.content;

        let response = UpdateNoteResponse { note: Some(note.clone()) };

        Ok(Response::new(response))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let state = Arc::new(RwLock::new(AppState::default()));

    let notes_service = NotesSevice { state };

    println!("Notes gRPC server listening on {}", addr);

    Server::builder()
        .add_service(NotesServer::new(notes_service))
        .serve(addr)
        .await?;

    Ok(())
}